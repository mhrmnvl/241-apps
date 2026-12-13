import type { ImportColumnDescriptor } from '../types'

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

export function formatErrorMessage(
  error: string | null | undefined,
  descriptors: ImportColumnDescriptor[],
): string {
  if (!error) return ''
  let msg = error.replace(/^Validation failed:\s*/i, '')

  for (const descriptor of descriptors) {
    if (!descriptor.messageLabel) continue
    const pattern = new RegExp(`\\b${escapeRegExp(descriptor.key)}\\b`, 'gi')
    msg = msg.replace(pattern, descriptor.messageLabel)
  }

  const replacements: readonly [RegExp, string][] = [
    [
      /must be a valid ISO 8601 date string/gi,
      'harus berupa tanggal yang valid',
    ],
    [/a valid ISO 8601 date string/gi, 'tanggal yang valid'],
    [/must be a valid email/gi, 'harus berupa email yang valid'],
    [/must be an email/gi, 'harus berupa email yang valid'],
    [/an email/gi, 'email yang valid'],
    [/must contain only numbers or \+/gi, 'hanya boleh berisi angka atau +'],
    [
      /must be one of the following values:\s*MALE(,\s*FEMALE)?/gi,
      'harus Laki-laki atau Perempuan',
    ],
    [/must be one of the following values:\s*/gi, 'harus salah satu dari: '],
    [
      /must be longer than or equal to (\d+) characters/gi,
      'harus minimal $1 karakter',
    ],
    [/longer than or equal to (\d+) characters/gi, 'minimal $1 karakter'],
    [/should not be empty/gi, 'tidak boleh kosong'],
    [
      /is duplicated in this file \(row (\d+)\)/gi,
      'ganda di berkas ini (baris $1)',
    ],
    [/is already registered/gi, 'sudah terdaftar di sistem'],
    [/is already taken/gi, 'sudah digunakan'],
    [/is required/gi, 'wajib diisi'],
    [/must be/gi, 'harus berupa'],
    [/\bmale\b/gi, 'Laki-laki'],
    [/\bfemale\b/gi, 'Perempuan'],
  ]

  for (const [pattern, replacement] of replacements) {
    msg = msg.replace(pattern, replacement)
  }

  const lines = Array.from(new Set(msg.split(';').map((l) => l.trim()))).filter(
    Boolean,
  )
  return lines
    .map((line) => line.charAt(0).toUpperCase() + line.slice(1))
    .join('; ')
}
