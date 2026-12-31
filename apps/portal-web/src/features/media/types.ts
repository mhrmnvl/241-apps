import type { components } from '@mts241alikhlash/portal-api'

export type MediaLibraryItem = components['schemas']['MediaLibraryItemDto']
export type UploadedPortalFile = components['schemas']['PortalFileResponseDto']

export interface MediaSelection {
  fileId: string
  originalName: string
  mimeType: string
  publicUrl: string
  previewUrl: string
  altText: string
  caption?: string
}
