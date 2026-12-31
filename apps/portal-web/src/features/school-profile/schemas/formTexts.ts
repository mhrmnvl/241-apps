import { z } from 'zod'
import { splitLines } from '../utils/splitLines'

export function requiredText(label: string, max: number) {
  return z
    .string()
    .trim()
    .min(1, `${label} wajib diisi.`)
    .max(max, `${label} maksimal ${max} karakter.`)
}

export function lines(noun: string, most: number, longest: number) {
  return z
    .string()
    .refine(
      (text) => splitLines(text).length <= most,
      `Maksimal ${most} ${noun}.`,
    )
    .refine(
      (text) => splitLines(text).every((line) => line.length <= longest),
      `Setiap ${noun} maksimal ${longest} karakter.`,
    )
}
