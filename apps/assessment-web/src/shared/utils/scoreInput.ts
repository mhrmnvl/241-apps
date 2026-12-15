export function sanitizeDecimalScoreInput(raw: string): string {
  const cleaned = raw.replace(/[^0-9.]/g, '')
  const [integerPart = '', ...decimals] = cleaned.split('.')
  return decimals.length > 0
    ? `${integerPart}.${decimals.join('')}`
    : integerPart
}

export function parseOptionalDecimalScore(raw: string): number | null {
  const trimmed = raw.trim()
  if (trimmed === '') return null
  if (!/^\d+(\.\d+)?$/.test(trimmed)) {
    throw new Error('Masukkan angka nilai yang valid (0–100).')
  }
  const parsed = Number(trimmed)
  if (!Number.isFinite(parsed)) {
    throw new Error('Masukkan angka nilai yang valid (0–100).')
  }
  return Math.max(0, Math.min(100, parsed))
}
