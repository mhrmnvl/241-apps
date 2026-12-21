import { spinWheelSessionSchema } from './types'
import type { SpinWheelSession } from './types'

export const SPIN_WHEEL_STORAGE_KEY = 'mts241-games-spin-wheel-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveSpinWheelSession(
  session: SpinWheelSession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(SPIN_WHEEL_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadSpinWheelSession(
  storage?: Storage,
): SpinWheelSession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(SPIN_WHEEL_STORAGE_KEY)
    if (!raw) return null
    const parsed = spinWheelSessionSchema.safeParse(JSON.parse(raw))
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearSpinWheelSession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(SPIN_WHEEL_STORAGE_KEY)
  } catch {
    return
  }
}
