import type {
  AnswerPayload,
  AnswerSyncState,
  SavedAnswer,
  StoredExamSession,
} from '../types'

export interface AnswerRow {
  questionId: string
  clientId: string
  answer: AnswerPayload
  updatedAtMillis: number
  syncState: AnswerSyncState
  confirmedAtMillis: number | null
}

export type AnswerRows = Map<string, AnswerRow>

export const STORAGE_PREFIX = 'cbt:answers:'

export function saveRows(
  storage: Storage,
  sessionId: string,
  rows: AnswerRows,
): void {
  try {
    const payload = JSON.stringify([...rows.values()] satisfies AnswerRow[])
    storage.setItem(`${STORAGE_PREFIX}${sessionId}`, payload)
  } catch {
    return
  }
}

export function loadRows(storage: Storage, sessionId: string): AnswerRows {
  try {
    const raw = storage.getItem(`${STORAGE_PREFIX}${sessionId}`)
    if (!raw) return new Map()
    const parsed = JSON.parse(raw) as AnswerRow[]
    if (!Array.isArray(parsed)) return new Map()
    return new Map(
      parsed
        .filter((row) => row && typeof row.questionId === 'string')
        .map((row) => [row.questionId, { ...row }]),
    )
  } catch {
    return new Map()
  }
}

export function clearRows(storage: Storage, sessionId: string): void {
  try {
    storage.removeItem(`${STORAGE_PREFIX}${sessionId}`)
  } catch {
    return
  }
}

export function restoreSessionAnswers(
  saved: SavedAnswer[],
  localRows: AnswerRows,
  newClientId: () => string,
  now: number,
): { answers: Map<string, AnswerPayload>; rows: AnswerRows } {
  const answers = new Map<string, AnswerPayload>()
  const rows = new Map<string, AnswerRow>()
  for (const row of saved) {
    if (!row.answer) continue
    answers.set(row.questionId, row.answer)
    rows.set(row.questionId, {
      questionId: row.questionId,
      clientId: newClientId(),
      answer: row.answer,
      updatedAtMillis: now,
      syncState: 'SERVER_CONFIRMED',
      confirmedAtMillis: now,
    })
  }
  for (const row of localRows.values()) {
    if (row.syncState === 'SERVER_CONFIRMED') continue
    rows.set(row.questionId, row)
    answers.set(row.questionId, row.answer)
  }
  return { answers, rows }
}

export function confirmSubmittedRows(
  rows: AnswerRows,
  pending: AnswerRow[],
  confirmedAt: number,
): void {
  for (const row of pending) {
    const current = rows.get(row.questionId)
    if (current?.clientId !== row.clientId) continue
    rows.set(row.questionId, {
      ...current,
      syncState: 'SERVER_CONFIRMED',
      confirmedAtMillis: confirmedAt,
    })
  }
}

export function readStoredSession(sessionId: string): StoredExamSession | null {
  try {
    const raw = window.sessionStorage.getItem(`cbt:deadline:${sessionId}`)
    return raw ? (JSON.parse(raw) as StoredExamSession) : null
  } catch {
    return null
  }
}

export function updateStoredDeadline(
  sessionId: string,
  deadline: number,
  serverTime: string,
): void {
  const key = `cbt:deadline:${sessionId}`
  try {
    const stored = JSON.parse(
      window.sessionStorage.getItem(key) ?? '{}',
    ) as Partial<StoredExamSession>
    window.sessionStorage.setItem(
      key,
      JSON.stringify({
        ...stored,
        deadline,
        serverTime: Date.parse(serverTime),
      }),
    )
  } catch {
    return
  }
}
