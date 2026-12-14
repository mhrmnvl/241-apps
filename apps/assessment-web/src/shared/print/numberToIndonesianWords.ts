const UNITS = [
  '',
  'satu',
  'dua',
  'tiga',
  'empat',
  'lima',
  'enam',
  'tujuh',
  'delapan',
  'sembilan',
] as const

export function numberToIndonesianWords(value: number): string {
  const n = Math.round(value)
  if (n < 0 || n > 100) {
    throw new RangeError(`Cannot spell ${value} in Indonesian words`)
  }
  if (n === 0) return 'nol'
  if (n === 100) return 'seratus'
  if (n === 10) return 'sepuluh'
  if (n === 11) return 'sebelas'
  if (n < 10) return UNITS[n]
  if (n < 20) return `${UNITS[n - 10]} belas`

  const tens = Math.floor(n / 10)
  const rest = n % 10
  const head = `${UNITS[tens]} puluh`
  return rest === 0 ? head : `${head} ${UNITS[rest]}`
}
