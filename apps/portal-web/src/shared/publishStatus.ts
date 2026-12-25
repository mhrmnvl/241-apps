import type { components } from '@mts241alikhlash/portal-api'

export const PUBLISH_STATUS_LABELS: Record<
  components['schemas']['ContentStatus'],
  string
> = {
  DRAFT: 'Draf',
  SCHEDULED: 'Terjadwal',
  PUBLISHED: 'Terbit',
  ARCHIVED: 'Arsip',
}
