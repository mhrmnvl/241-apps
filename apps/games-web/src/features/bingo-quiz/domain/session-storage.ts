import { bingoSessionSchema } from './types'
import type { BingoSession } from './types'

export const BINGO_STORAGE_KEY = 'mts241-games-bingo-session'

function resolveStorage(storage?: Storage): Storage | null {
  if (storage) return storage
  if (typeof window === 'undefined') return null
  try {
    return window.sessionStorage
  } catch {
    return null
  }
}

export function saveBingoSession(
  session: BingoSession,
  storage?: Storage,
): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.setItem(BINGO_STORAGE_KEY, JSON.stringify(session))
  } catch {
    return
  }
}

export function loadBingoSession(storage?: Storage): BingoSession | null {
  const target = resolveStorage(storage)
  if (!target) return null
  try {
    const raw = target.getItem(BINGO_STORAGE_KEY)
    if (!raw) return null
    const parsed = bingoSessionSchema.safeParse(JSON.parse(raw))
    return parsed.success ? parsed.data : null
  } catch {
    return null
  }
}

export function clearBingoSession(storage?: Storage): void {
  const target = resolveStorage(storage)
  if (!target) return
  try {
    target.removeItem(BINGO_STORAGE_KEY)
  } catch {
    return
  }
}
