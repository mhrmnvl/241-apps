import { jeopardySessionSchema } from './types'
import type { JeopardySession } from './types'

export const JEOPARDY_STORAGE_KEY = 'mts241-games-jeopardy-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveJeopardySession(
  session: JeopardySession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(JEOPARDY_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadJeopardySession(storage?: Storage): JeopardySession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(JEOPARDY_STORAGE_KEY)
    if (!raw) return null
    const parsed = jeopardySessionSchema.safeParse(JSON.parse(raw))
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearJeopardySession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(JEOPARDY_STORAGE_KEY)
  } catch {
    return
  }
}
