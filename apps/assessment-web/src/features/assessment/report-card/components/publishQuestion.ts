import type { ActionQuestion } from '@mts241alikhlash/ui'
import type { ReportCardDto } from '../types'

export const hasScores = (row: ReportCardDto) =>
  row.totalAverage !== null && row.totalAverage !== undefined

export function publishQuestion(
  row: ReportCardDto,
): ActionQuestion | undefined {
  const name = row.enrollment?.student?.user?.profile?.name ?? 'siswa ini'
  if (row.isPublished) {
    return {
      title: 'Batalkan Penerbitan Rapor?',
      description: `Rapor ${name} dikembalikan ke draf dan tidak lagi terlihat oleh siswa dan orang tua.`,
    }
  }
  if (!hasScores(row)) return undefined
  return {
    title: 'Terbitkan Rapor?',
    description: `Rapor ${name} langsung terlihat oleh siswa dan orang tua.`,
  }
}
