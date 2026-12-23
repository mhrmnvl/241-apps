import platform from '../errors/platform.json'
import {
  formatDate,
  formatNumber,
  formatRupiah,
  formatTime,
  type DateValue,
} from './format'

export type ErrorSentences = Record<string, string>

export interface Refusal {
  code: string
  message: string
  data: Record<string, unknown>
}

const PLACEHOLDER = /\{(\w+)(?::(\w+))?\}/g
const CHOICES = new Intl.ListFormat('id', { type: 'disjunction' })

const sentences = new Map(Object.entries<string>(platform))

const JOINED_BY_SPACE = new Set(['item', 'refusal'])

const FORMATTERS: Record<
  string,
  (value: unknown, name: string) => string | undefined
> = {
  money: (value) => formatRupiah(Number(value)),
  number: (value) => formatNumber(Number(value)),
  date: (value) => formatDate(value as DateValue),
  time: (value) => formatTime(value as DateValue),
  item: (value, name) =>
    errorSentence(`item.${name}`, value as Record<string, unknown>),
  refusal: (value) => refusalSentence(value as Refusal),
}

export function addErrorSentences(catalog: ErrorSentences): void {
  for (const [code, sentence] of Object.entries(catalog)) {
    sentences.set(code, sentence)
  }
}

function show(name: string, format: string, value: unknown): string {
  if (Array.isArray(value)) {
    if (value.length === 0) return '-'
    const items = value.map((item) => show(name, format, item))
    if (format === 'or') return CHOICES.format(items)
    return items.join(JOINED_BY_SPACE.has(format) ? ' ' : ', ')
  }
  const text = String(value)
  return (
    FORMATTERS[format]?.(value, name) ??
    sentences.get(`${name}.${text}`) ??
    text
  )
}

export function errorSentence(
  code: string,
  data: Record<string, unknown>,
): string | undefined {
  const sentence = sentences.get(code)
  if (sentence === undefined) return undefined
  const names = [...sentence.matchAll(PLACEHOLDER)].map((match) => match[1])
  if (names.some((name) => (data[name ?? ''] ?? null) === null)) {
    return undefined
  }
  return sentence.replace(PLACEHOLDER, (_, name: string, format = '') =>
    show(name, String(format), data[name]),
  )
}

export function refusalSentence({ code, message, data }: Refusal): string {
  return errorSentence(code, data) ?? message
}
