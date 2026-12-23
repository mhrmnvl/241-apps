import { getIndonesianErrorMessage, translateKnownError } from './error-handler'

const STATUS_TEXT =
  /^(?:bad request|unauthorized|forbidden|not found|conflict|unprocessable entity|internal server error|request failed with status \d+)$/i
const SHARED_STATUSES = new Set([401, 403, 408, 413, 429])

function record(value: unknown): Record<string, unknown> {
  return typeof value === 'object' && value !== null ? { ...value } : {}
}

function text(value: unknown): string {
  return typeof value === 'string' ? value.trim() : ''
}

function readFailure(error: unknown) {
  const source = record(error)
  const response = record(source.response)
  const data = record(response.data)
  return {
    code: text(source.code) || text(data.code),
    status: typeof response.status === 'number' ? response.status : 0,
    message: data.message,
  }
}

export function createErrorReader(messages: Record<string, string> = {}) {
  return (error: unknown, fallback: string): string => {
    const { code, status, message } = readFailure(error)
    if (Object.hasOwn(messages, code)) return messages[code] ?? fallback
    if (status >= 400 && status < 500 && !SHARED_STATUSES.has(status)) {
      if (Array.isArray(message)) {
        const joined = message.map(text).filter(Boolean).join(', ')
        return joined || fallback
      }
      const single = text(message)
      if (STATUS_TEXT.test(single)) return fallback
      if (single) return translateKnownError(single) ?? single
    }
    return getIndonesianErrorMessage(error, fallback)
  }
}
