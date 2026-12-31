import { readFailure } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { FileUsageReference } from '../types'

const OWNERS: Record<FileUsageReference['ownerType'], string> = {
  post: 'Konten',
  agenda: 'Agenda',
  album: 'Album',
  page: 'Halaman',
  profile: 'Profil Madrasah',
  work: 'Mading Siswa',
}

export function usageLabel(usage: FileUsageReference): string {
  const owner = OWNERS[usage.ownerType]
  if (usage.ownerType !== 'profile') return `${owner} "${usage.title}"`
  return usage.isPublic ? owner : `Draf ${owner}`
}

export function fileUsageReferences(error: unknown): FileUsageReference[] {
  const { code, data } = readFailure(error)
  return code === 'FILE_IN_USE' && Array.isArray(data.references)
    ? (data.references as FileUsageReference[])
    : []
}
