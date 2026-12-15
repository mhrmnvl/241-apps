import { toast } from 'vue-sonner'
import {
  buildFinalScoreHtml,
  closePrintTab,
  openPrintTab,
  writeAndPrintHtml,
} from '@/shared/print'
import { finalScoreApi } from '../api/finalScoreApi'
import type { FinalScoreSubjectDto, ManualScoreInput } from '../types'

const sentAtFormatter = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  timeZone: 'Asia/Jakarta',
})

export function formatFinalScoreSendStatus(
  submission: FinalScoreSubjectDto['submission'],
  canEditManual: boolean,
  hasUnsentChanges: boolean,
): string {
  if (!submission) return 'Belum dikirim ke wali kelas'
  const by = submission.submittedByName
    ? ` oleh ${submission.submittedByName}`
    : ''
  const sent = `Dikirim ${sentAtFormatter.format(new Date(submission.submittedAt))}${by}`
  return canEditManual && hasUnsentChanges
    ? `${sent} · Ada perubahan yang belum dikirim`
    : sent
}

export function buildManualScorePayload(
  students: { enrollmentId: string }[],
  draft: Record<string, string>,
): ManualScoreInput[] {
  return students.map((student) => {
    const value = (draft[student.enrollmentId] ?? '').trim()
    return {
      enrollmentId: student.enrollmentId,
      score: value === '' ? null : Math.min(100, Number(value)),
    }
  })
}

export async function printSubjectFinalScore(
  classroomId: string,
  subjectId: string,
  semesterId: string | undefined,
): Promise<void> {
  const tab = openPrintTab()
  if (!tab) {
    toast.error('Pop-up diblokir browser. Izinkan pop-up untuk mencetak.')
    return
  }
  try {
    const dto = await finalScoreApi.getSubject(
      classroomId,
      subjectId,
      semesterId,
    )
    await writeAndPrintHtml(tab, buildFinalScoreHtml(dto))
  } catch {
    closePrintTab(tab)
    toast.error('Gagal mencetak nilai akhir.')
  }
}
