import type { components } from '@mts241alikhlash/admission-api'

export type DownloadAdminDto = components['schemas']['DownloadAdminDto']

export interface DownloadSavePayload {
  title: string
  description: string
  isActive: boolean
  file?: File | null
}
