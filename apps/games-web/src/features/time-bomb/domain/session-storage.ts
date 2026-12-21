import { timeBombSessionSchema } from './types'
import type { TimeBombSession } from './types'

export const TIME_BOMB_STORAGE_KEY = 'mts241-games-time-bomb-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveTimeBombSession(
  session: TimeBombSession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(TIME_BOMB_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadTimeBombSession(storage?: Storage): TimeBombSession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(TIME_BOMB_STORAGE_KEY)
    if (!raw) return null
    const parsed = timeBombSessionSchema.safeParse(JSON.parse(raw))
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearTimeBombSession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(TIME_BOMB_STORAGE_KEY)
  } catch {
    return
  }
}
