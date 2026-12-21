import { tugOfWarSessionSchema } from './types'
import type { TugOfWarSession } from './types'

export const TUG_OF_WAR_STORAGE_KEY = 'mts241-games-tug-of-war-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveTugOfWarSession(
  session: TugOfWarSession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(TUG_OF_WAR_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadTugOfWarSession(storage?: Storage): TugOfWarSession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(TUG_OF_WAR_STORAGE_KEY)
    if (!raw) return null
    const parsed = tugOfWarSessionSchema.safeParse(JSON.parse(raw))
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearTugOfWarSession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(TUG_OF_WAR_STORAGE_KEY)
  } catch {
    return
  }
}
