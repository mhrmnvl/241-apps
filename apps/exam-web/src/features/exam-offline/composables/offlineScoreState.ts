import { examOfflineService } from '../services/examOfflineService'
import type {
  OfflineRosterRow,
  OfflineSchedule,
  SaveOfflineScorePayload,
} from '../types'
import { parseScore } from '../utils/score'

export type RowStatus = 'idle' | 'saving' | 'saved' | 'invalid' | 'error'

export interface RowState {
  status: RowStatus
  message: string | null
}

export interface RowDraft {
  score: string
  note: string
}

export const SAVE_DELAY_MS = 300
export const NOTE_UNSAVED = 'Catatan belum tersimpan.'

export const scoreText = (value: number | null | undefined) =>
  value == null ? '' : String(value).replace('.', ',')

export function adoptRowDraft(
  drafts: Record<string, RowDraft>,
  row: OfflineRosterRow,
) {
  drafts[row.studentId] = {
    score: scoreText(row.rawScore),
    note: row.note ?? '',
  }
}

export function applyRosterDrafts(
  list: OfflineRosterRow[],
  drafts: Record<string, RowDraft>,
  rowStates: Record<string, RowState>,
) {
  for (const row of list) {
    adoptRowDraft(drafts, row)
    rowStates[row.studentId] = { status: 'idle', message: null }
  }
}

export async function loadScheduleAndRoster(
  scheduleId: string,
): Promise<
  | { ok: true; schedule: OfflineSchedule; roster: OfflineRosterRow[] }
  | { ok: false; error: string }
> {
  const [schedules, roster] = await Promise.all([
    examOfflineService.loadSchedules(),
    examOfflineService.loadRoster(scheduleId),
  ])
  if (!schedules.success) return { ok: false, error: schedules.error }
  const found =
    schedules.data.find((item) => item.scheduleId === scheduleId) ?? null
  if (found === null) return { ok: false, error: 'Jadwal tidak ditemukan.' }
  if (!roster.success) return { ok: false, error: roster.error }
  return { ok: true, schedule: found, roster: roster.data }
}

export function payloadForRow(
  row: OfflineRosterRow | undefined,
  draft: RowDraft | undefined,
  maxScore: number,
): SaveOfflineScorePayload | null | string {
  if (!row || !draft || row.status === 'ABSENT') return null
  const parsed = parseScore(draft.score, maxScore)
  if (!parsed.ok) return parsed.error
  const noteChanged = draft.note !== (row.note ?? '')
  if (parsed.value === (row.rawScore ?? null) && !noteChanged) return null
  return noteChanged
    ? { rawScore: parsed.value, note: draft.note }
    : { rawScore: parsed.value }
}

export function offlineRosterCounts(rows: OfflineRosterRow[]) {
  return {
    scored: rows.filter((item) => item.status === 'SCORED').length,
    absent: rows.filter((item) => item.status === 'ABSENT').length,
    missing: rows.filter((item) => item.status === 'MISSING').length,
    sent: rows.filter(
      (item) => item.status === 'SCORED' && item.publication === 'SENT',
    ).length,
  }
}

export function blockingRosterRows(
  rows: OfflineRosterRow[],
  rowStates: Record<string, RowState>,
  payloadOf: (studentId: string) => SaveOfflineScorePayload | null | string,
) {
  return rows.filter((item) => {
    const status = rowStates[item.studentId]?.status
    return (
      status === 'invalid' ||
      (status === 'error' && payloadOf(item.studentId) !== null)
    )
  })
}
