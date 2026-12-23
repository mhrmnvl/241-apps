import type { DashboardClassActivityRecap } from '../../shared/types'

const PAYER_GROUP_LABELS: Record<
  DashboardClassActivityRecap['payerGroup'],
  string
> = {
  CLASS: 'Kelas',
  ALUMNI: 'Alumni',
  APPLICANT: 'Pendaftar PPDB',
  OTHER: 'Lainnya',
}

export function recapGroupLabel(row: DashboardClassActivityRecap): string {
  return row.classLabel ?? PAYER_GROUP_LABELS[row.payerGroup]
}
