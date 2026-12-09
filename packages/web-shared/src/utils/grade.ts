const ROMAN = [
  'I',
  'II',
  'III',
  'IV',
  'V',
  'VI',
  'VII',
  'VIII',
  'IX',
  'X',
  'XI',
  'XII',
]

export function gradeText(name: string | null | undefined): string {
  if (!name) return '-'
  const short = name.replace(/^(?:kelas|tingkat)\s+/i, '')
  return /^\d+$/.test(short) ? (ROMAN[Number(short) - 1] ?? short) : short
}
