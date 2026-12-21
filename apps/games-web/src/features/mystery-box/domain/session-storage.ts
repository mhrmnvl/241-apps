import { mysteryBoxSessionSchema } from './types'
import type { MysteryBoxSession } from './types'

export const SESSION_STORAGE_KEY = 'mts241-games-mystery-box-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveMysteryBoxSession(
  session: MysteryBoxSession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(SESSION_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadMysteryBoxSession(
  storage?: Storage,
): MysteryBoxSession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(SESSION_STORAGE_KEY)
    if (!raw) return null
    const decoded: unknown = JSON.parse(raw)
    const parsed = mysteryBoxSessionSchema.safeParse(decoded)
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearMysteryBoxSession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(SESSION_STORAGE_KEY)
  } catch {
    return
  }
}
