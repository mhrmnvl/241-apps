import type { ClassValue } from 'clsx'
import { clsx } from 'clsx'
import { extendTailwindMerge } from 'tailwind-merge'

const twMerge = extendTailwindMerge({
  extend: { classGroups: { 'font-size': [{ text: ['control', 'md'] }] } },
})

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

export function formatEntityName(
  name: string | undefined | null,
  deletedAt?: string | Date | null,
): string {
  if (!name) return ''
  let cleanName: string = name
  const parts = name.split('_deleted_')
  if (parts.length > 1 && parts[0]) {
    cleanName = parts[0]
    return `${cleanName} (Terhapus)`
  }

  if (deletedAt) {
    return `${cleanName} (Terhapus)`
  }

  return cleanName
}

export function toDateInputValue(date: Date = new Date()): string {
  const offsetMs = date.getTimezoneOffset() * 60 * 1000
  return new Date(date.getTime() - offsetMs).toISOString().slice(0, 10)
}
