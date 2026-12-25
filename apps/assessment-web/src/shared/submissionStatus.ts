import type { components } from '@mts241alikhlash/assessment-api'
import type { BadgeVariants } from '@mts241alikhlash/ui/badge'

export type SubmissionStatus = components['schemas']['SubmissionStatus']

export const SUBMISSION_STATUS_BADGES = {
  NOT_SUBMITTED: { label: 'Belum Terkirim', variant: 'destructive' },
  SUBMITTED: { label: 'Terkirim', variant: 'success' },
  OUTDATED: { label: 'Perlu Kirim Ulang', variant: 'warning' },
} satisfies Record<
  SubmissionStatus,
  { label: string; variant: BadgeVariants['variant'] }
>
