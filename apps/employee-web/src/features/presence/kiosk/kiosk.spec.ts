// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { KioskHttpError } from '@/shared/api/kioskClient'
import { useServerClock } from './composables/useServerClock'
import { useScanQueue } from './composables/useScanQueue'
import {
  kioskService,
  MAX_FLUSH_BATCH_SIZE,
  type ScanQueuePort,
} from './services/kioskService'
import { kioskApi } from './api/kioskApi'
import KioskView from './views/KioskView.vue'
import type { ApiScanResult, QueuedScan } from './types'

function createFakeIndexedDb() {
  const storeMap = new Map<string, QueuedScan>()
  const makeRequest = <T>(getValue: () => T) => {
    const req: {
      result?: T
      onsuccess: (() => void) | null
      onerror: (() => void) | null
    } = {
      onsuccess: null,
      onerror: null,
    }
    queueMicrotask(() => {
      req.result = getValue()
      req.onsuccess?.()
    })
    return req
  }
  const fakeDb = {
    objectStoreNames: { contains: () => true },
    createObjectStore: vi.fn(),
    transaction: () => {
      const tx = {
        oncomplete: null as (() => void) | null,
        onabort: null as (() => void) | null,
        onerror: null as (() => void) | null,
        objectStore: () => ({
          put: (item: QueuedScan) => {
            storeMap.set(item.clientEventId, item)
            const req = makeRequest(() => item.clientEventId)
            queueMicrotask(() => tx.oncomplete?.())
            return req
          },
          getAll: () => makeRequest(() => Array.from(storeMap.values())),
          delete: (id: string) => {
            storeMap.delete(id)
            const req = makeRequest(() => undefined)
            queueMicrotask(() => tx.oncomplete?.())
            return req
          },
          count: () => makeRequest(() => storeMap.size),
        }),
      }
      return tx
    },
  }
  return {
    open: () => {
      const req = {
        result: fakeDb,
        onupgradeneeded: null as (() => void) | null,
        onsuccess: null as (() => void) | null,
        onerror: null as (() => void) | null,
      }
      queueMicrotask(() => {
        req.onupgradeneeded?.()
        req.onsuccess?.()
      })
      return req
    },
  }
}

function createMemoryQueue(): ScanQueuePort & { items: QueuedScan[] } {
  const items: QueuedScan[] = []
  return {
    items,
    enqueue: (scan) => {
      items.push(scan)
      return Promise.resolve()
    },
    all: () => Promise.resolve([...items]),
    acknowledge: (ids) => {
      const idSet = new Set(ids)
      for (let i = items.length - 1; i >= 0; i -= 1) {
        if (idSet.has(items[i]?.clientEventId ?? '')) items.splice(i, 1)
      }
      return Promise.resolve()
    },
    refreshCount: () => Promise.resolve(),
  }
}

afterEach(() => {
  vi.restoreAllMocks()
  vi.useRealTimers()
  localStorage.clear()
})

describe('Kiosk clock, queue, service, and view', () => {
  it('computes monotonic occurredAt and staleness in useServerClock', () => {
    let mono = 1_000
    vi.spyOn(performance, 'now').mockImplementation(() => mono)
    const clock = useServerClock()
    expect(clock.deriveOccurredAt()).toBeNull()
    expect(clock.isAnchorStale()).toBe(true)

    clock.setAnchor({
      anchorId: 'anc-1',
      serverTime: '2026-03-10T07:00:00.000Z',
      maxOfflineWindowHours: 8,
    })
    mono = 61_000
    expect(clock.deriveOccurredAt()).toBe('2026-03-10T07:01:00.000Z')
    expect(clock.isAnchorStale()).toBe(false)

    mono = 1_000 + 9 * 3_600_000
    expect(clock.isAnchorStale()).toBe(true)
  })

  it('enqueues, reads, and acknowledges scans in useScanQueue via IndexedDB', async () => {
    vi.stubGlobal('indexedDB', createFakeIndexedDb())
    const queue = useScanQueue()
    await queue.enqueue({
      clientEventId: 'ev-1',
      code: 'QR1',
      occurredAt: '2026-03-10T07:00:00Z',
      clockAnchorId: 'anc-1',
    })
    expect(queue.pendingCount.value).toBe(1)
    expect(await queue.all()).toHaveLength(1)

    await queue.acknowledge(['ev-1'])
    expect(queue.pendingCount.value).toBe(0)
    vi.unstubAllGlobals()
  })

  it('handles HTTP errors without queuing, queues network errors with fresh anchor, and flushes in 500-item chunks', async () => {
    const clock = useServerClock()
    clock.setAnchor({
      anchorId: 'anc-1',
      serverTime: '2026-03-10T07:00:00.000Z',
      maxOfflineWindowHours: 8,
    })
    const queue = createMemoryQueue()

    vi.spyOn(kioskApi, 'scan').mockRejectedValueOnce(
      new KioskHttpError(401, 'Unauthorized'),
    )
    const authRes = await kioskService.submit('CODE1', clock, queue)
    expect(authRes.queued).toBe(false)
    expect(authRes.result.outcome).toBe('REJECTED_ERROR')
    expect(queue.items).toHaveLength(0)

    vi.spyOn(kioskApi, 'scan').mockRejectedValueOnce(
      new TypeError('Failed to fetch'),
    )
    const offlineRes = await kioskService.submit('CODE2', clock, queue)
    expect(offlineRes.queued).toBe(true)
    expect(queue.items).toHaveLength(1)

    const staleClock = useServerClock()
    vi.spyOn(kioskApi, 'scan').mockRejectedValueOnce(new TypeError('Offline'))
    const staleRes = await kioskService.submit('CODE3', staleClock, queue)
    expect(staleRes.queued).toBe(false)
    expect(staleRes.result.outcome).toBe('REJECTED_OFFLINE')

    const bigQueue = createMemoryQueue()
    for (let i = 0; i < MAX_FLUSH_BATCH_SIZE + 5; i += 1) {
      bigQueue.items.push({
        clientEventId: `ev-${i}`,
        code: 'QR',
        occurredAt: '2026-03-10T07:00:00Z',
        clockAnchorId: 'anc-1',
      })
    }
    const flushSpy = vi.spyOn(kioskApi, 'flush').mockImplementation((scans) =>
      Promise.resolve(
        scans.map((s) => ({
          clientEventId: s.clientEventId,
          accepted: true,
          outcome: 'ACCEPTED' as const,
        })),
      ),
    )
    const flushed = await kioskService.flush(bigQueue)
    expect(flushSpy).toHaveBeenCalledTimes(2)
    expect(flushed.cleared).toBe(MAX_FLUSH_BATCH_SIZE + 5)
    expect(bigQueue.items).toHaveLength(0)
  })

  it('migrates legacy localStorage token and renders KioskView with 4s feedback reset', async () => {
    vi.useFakeTimers()
    localStorage.setItem('presence_kiosk_device_token', 'LEGACY-TOK')
    const pairSpy = vi.spyOn(kioskApi, 'pair').mockResolvedValue(undefined)
    await kioskService.migrateLegacyToken()
    expect(pairSpy).toHaveBeenCalledWith('LEGACY-TOK')
    expect(localStorage.getItem('presence_kiosk_device_token')).toBeNull()
    expect(localStorage.getItem('presence_kiosk_paired')).toBe('1')

    vi.stubGlobal('indexedDB', createFakeIndexedDb())
    vi.spyOn(kioskApi, 'getClockAnchor').mockResolvedValue({
      anchorId: 'anc-1',
      serverTime: '2026-03-10T07:00:00.000Z',
      maxOfflineWindowHours: 8,
    })
    const okResult: ApiScanResult = {
      outcome: 'ACCEPTED',
      direction: 'CHECK_IN',
      dayStatus: 'PRESENT',
      lateMinutes: 0,
      recordedAt: '2026-03-10T07:00:00.000Z',
      person: { displayName: 'Budi Santoso', subjectType: 'EMPLOYEE' },
    }
    vi.spyOn(kioskApi, 'scan').mockResolvedValue(okResult)

    const wrapper = mount(KioskView)
    await flushPromises()
    const input = wrapper.find('input')
    await input.setValue('QR-BUDI')
    await input.trigger('keyup.enter')
    await flushPromises()

    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.text()).toContain('Masuk')

    vi.advanceTimersByTime(4_100)
    await flushPromises()
    expect(wrapper.text()).toContain('Tempelkan kartu Anda')
    vi.unstubAllGlobals()
  })

  it('records a card that is scanned while the one before it is still being sent', async () => {
    localStorage.setItem('presence_kiosk_paired', '1')
    vi.stubGlobal('indexedDB', createFakeIndexedDb())
    vi.spyOn(kioskApi, 'getClockAnchor').mockRejectedValue(new TypeError())
    const answers: ((result: ApiScanResult) => void)[] = []
    const scanSpy = vi
      .spyOn(kioskApi, 'scan')
      .mockReset()
      .mockImplementation(
        () => new Promise((resolve) => void answers.push(resolve)),
      )
    const result = (displayName: string): ApiScanResult => ({
      outcome: 'ACCEPTED',
      direction: 'CHECK_IN',
      dayStatus: 'PRESENT',
      lateMinutes: 0,
      recordedAt: '2026-03-10T07:00:00.000Z',
      person: { displayName, subjectType: 'EMPLOYEE' },
    })
    const wrapper = mount(KioskView)
    await flushPromises()
    const input = wrapper.find('input')
    for (const code of ['QR-BUDI', 'QR-SITI', 'QR-SITI']) {
      await input.setValue(code)
      await input.trigger('keyup.enter')
    }
    expect(scanSpy.mock.calls.map(([scan]) => scan.code)).toEqual(['QR-BUDI'])

    answers[0](result('Budi'))
    await flushPromises()
    answers[1](result('Siti'))
    await flushPromises()

    expect(scanSpy.mock.calls.map(([scan]) => scan.code)).toEqual([
      'QR-BUDI',
      'QR-SITI',
    ])
    expect(wrapper.text()).toContain('Siti')
    wrapper.unmount()
    vi.unstubAllGlobals()
  })
})
