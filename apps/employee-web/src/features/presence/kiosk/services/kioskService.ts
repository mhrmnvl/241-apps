import { KioskHttpError } from '@/shared/api/kioskClient'
import { kioskApi } from '../api/kioskApi'
import type { ClockAnchor, QueuedScan, ScanResult } from '../types'

const LEGACY_TOKEN_KEY = 'presence_kiosk_device_token'
const PAIRED_KEY = 'presence_kiosk_paired'

export interface ScanQueuePort {
  enqueue: (scan: QueuedScan) => Promise<void>
  all: () => Promise<QueuedScan[]>
  acknowledge: (ids: string[]) => Promise<void>
  refreshCount: () => Promise<void>
}

export interface ClockPort {
  anchorId: { value: string | null }
  setAnchor: (anchor: ClockAnchor) => void
  deriveOccurredAt: () => string | null
  isAnchorStale: () => boolean
}

export const MAX_FLUSH_BATCH_SIZE = 500

export const QUEUED: ScanResult = {
  outcome: 'ACCEPTED',
  direction: 'NONE',
  dayStatus: 'PRESENT',
  lateMinutes: 0,
  recordedAt: '',
}

export const kioskService = {
  isPaired: () =>
    localStorage.getItem(PAIRED_KEY) === '1' ||
    localStorage.getItem(LEGACY_TOKEN_KEY) !== null,

  pair: async (token: string): Promise<boolean> => {
    try {
      await kioskApi.pair(token)
      localStorage.setItem(PAIRED_KEY, '1')
      return true
    } catch {
      return false
    }
  },

  migrateLegacyToken: async (): Promise<void> => {
    const legacy = localStorage.getItem(LEGACY_TOKEN_KEY)
    if (legacy && (await kioskService.pair(legacy))) {
      localStorage.removeItem(LEGACY_TOKEN_KEY)
    }
  },

  syncClock: async (clock: ClockPort): Promise<boolean> => {
    try {
      const anchor = await kioskApi.getClockAnchor()
      clock.setAnchor(anchor)
      return true
    } catch {
      return false
    }
  },

  submit: async (
    code: string,
    clock: ClockPort,
    queue: ScanQueuePort,
  ): Promise<{ result: ScanResult; queued: boolean }> => {
    const scan: QueuedScan = {
      clientEventId: crypto.randomUUID(),
      code,
      occurredAt: null,
      clockAnchorId: null,
    }

    try {
      const result = await kioskApi.scan(scan)
      return { result, queued: false }
    } catch (error: unknown) {
      const isHttpError = error instanceof KioskHttpError
      const occurredAt = clock.deriveOccurredAt()
      if (
        isHttpError ||
        !clock.anchorId.value ||
        clock.isAnchorStale() ||
        !occurredAt
      ) {
        return {
          result: {
            ...QUEUED,
            outcome: isHttpError ? 'REJECTED_ERROR' : 'REJECTED_OFFLINE',
            rejectionReason: isHttpError
              ? 'Scan gagal diproses. Periksa kartu atau perangkat.'
              : 'Jam perangkat perlu disinkronkan sebelum scan offline.',
          },
          queued: false,
        }
      }
      try {
        await queue.enqueue({
          ...scan,
          occurredAt,
          clockAnchorId: clock.anchorId.value,
        })
      } catch {
        return {
          result: {
            ...QUEUED,
            outcome: 'REJECTED_ERROR',
            rejectionReason:
              'Scan tidak tersimpan. Periksa penyimpanan perangkat.',
          },
          queued: false,
        }
      }
      return {
        result: { ...QUEUED, recordedAt: new Date().toISOString() },
        queued: true,
      }
    }
  },

  flush: async (
    queue: ScanQueuePort,
  ): Promise<{ sent: number; cleared: number }> => {
    const pending = await queue.all()
    let sent = 0
    let cleared = 0

    for (let from = 0; from < pending.length; from += MAX_FLUSH_BATCH_SIZE) {
      const chunk = pending.slice(from, from + MAX_FLUSH_BATCH_SIZE)
      try {
        const results = await kioskApi.flush(chunk)
        const settled = results
          .filter((entry) => entry.accepted)
          .map((entry) => entry.clientEventId)
        await queue.acknowledge(settled)
        sent += chunk.length
        cleared += settled.length
      } catch {
        break
      }
    }

    return { sent, cleared }
  },
}
