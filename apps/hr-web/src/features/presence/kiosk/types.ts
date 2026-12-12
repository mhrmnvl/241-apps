import type { components } from '@mts241alikhlash/presence-api'

export type ClockAnchor = components['schemas']['ClockAnchor']
export type QueuedScan = components['schemas']['RecordScanInput']
export type BatchScanResult = components['schemas']['BatchScanResultDto']
export type ApiScanResult = components['schemas']['ScanResultDto']
export type KioskScanOutcome =
  components['schemas']['ScanOutcome'] | 'REJECTED_ERROR' | 'REJECTED_OFFLINE'

export type ScanResult = Omit<ApiScanResult, 'outcome'> & {
  outcome: KioskScanOutcome
}
