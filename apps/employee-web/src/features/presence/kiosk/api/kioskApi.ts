import { kioskRequest } from '@/shared/api/kioskClient'
import type {
  ApiScanResult,
  BatchScanResult,
  ClockAnchor,
  QueuedScan,
} from '../types'

interface ApiEnvelope<T> {
  data: T
}

export const kioskApi = {
  async pair(token: string): Promise<void> {
    await kioskRequest('/presence/scans/pair', {
      method: 'POST',
      bearerToken: token,
    })
  },

  async getClockAnchor(): Promise<ClockAnchor> {
    const res = await kioskRequest<ApiEnvelope<ClockAnchor>>(
      '/presence/scans/clock',
    )
    return res.data
  },

  async scan(body: QueuedScan): Promise<ApiScanResult> {
    const res = await kioskRequest<ApiEnvelope<ApiScanResult>>(
      '/presence/scans',
      {
        method: 'POST',
        body,
      },
    )
    return res.data
  },

  async flush(scans: QueuedScan[]): Promise<BatchScanResult[]> {
    const res = await kioskRequest<ApiEnvelope<BatchScanResult[]>>(
      '/presence/scans/batch',
      {
        method: 'POST',
        body: { scans },
      },
    )
    return res.data ?? []
  },
}
