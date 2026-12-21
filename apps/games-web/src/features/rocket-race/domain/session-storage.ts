import { rocketRaceSessionSchema } from './types'
import type { RocketRaceSession } from './types'

export const ROCKET_RACE_STORAGE_KEY = 'mts241-games-rocket-race-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveRocketRaceSession(
  session: RocketRaceSession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(ROCKET_RACE_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadRocketRaceSession(
  storage?: Storage,
): RocketRaceSession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(ROCKET_RACE_STORAGE_KEY)
    if (!raw) return null
    const parsed = rocketRaceSessionSchema.safeParse(JSON.parse(raw))
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearRocketRaceSession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(ROCKET_RACE_STORAGE_KEY)
  } catch {
    return
  }
}
