export interface DeleteActionCallbacks {
  closeAlert: () => void
  setLoading: (state: boolean) => void
}

export function clampPageLimit(limit: number): number {
  if (!Number.isFinite(limit) || limit < 1) return 10
  return Math.min(Math.floor(limit), 100)
}
