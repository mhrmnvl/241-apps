import { errorSentence } from './error-sentences'
import {
  isServiceUnavailable,
  SERVICE_FAULT_MESSAGE,
  serviceUnavailableMessage,
} from './service-error'

const STATUS_MESSAGES: Record<number, string> = {
  400: 'Permintaan tidak valid. Periksa kembali data yang Anda kirim.',
  401: 'Sesi Anda telah berakhir. Silakan login kembali.',
  403: 'Anda tidak memiliki izin untuk melakukan aksi ini.',
  404: 'Data yang diminta tidak ditemukan.',
  408: 'Permintaan melebihi batas waktu. Silakan coba lagi.',
  409: 'Data tersebut sudah ada atau konflik dengan data lain.',
  413: 'Ukuran file terlalu besar.',
  422: 'Data yang dikirim tidak dapat diproses. Periksa kembali isian Anda.',
  429: 'Terlalu banyak permintaan. Silakan tunggu beberapa saat.',
  500: SERVICE_FAULT_MESSAGE,
}

function toRecord(value: unknown): Record<string, unknown> {
  return typeof value === 'object' && value !== null ? { ...value } : {}
}

function toText(value: unknown): string {
  return typeof value === 'string' ? value.trim() : ''
}

export function readFailure(error: unknown) {
  const source = toRecord(error)
  const response = toRecord(source.response)
  const body = toRecord(response.data)
  const { message } = body
  return {
    code: toText(source.code) || toText(body.code),
    data: toRecord(body.data),
    status: typeof response.status === 'number' ? response.status : 0,
    message: (Array.isArray(message) ? message : [message])
      .map(toText)
      .filter(Boolean)
      .join(', '),
  }
}

export function createErrorReader(messages: Record<string, string> = {}) {
  return (error: unknown, fallback: string): string => {
    const { code, data, status, message } = readFailure(error)
    if (Object.hasOwn(messages, code)) return messages[code] ?? fallback
    const sentence = errorSentence(code, data)
    if (sentence) return sentence
    const isRefusal = status >= 400 && status < 500 && status !== 401
    if (isRefusal && message) return message
    if (isServiceUnavailable(error)) return serviceUnavailableMessage(error)
    return STATUS_MESSAGES[status] ?? fallback
  }
}

export const readServiceError = createErrorReader()
