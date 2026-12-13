import { API_BASE_URL } from '@mts241alikhlash/web-shared/utils/auth-session'

export type KioskErrorBody = Record<string, unknown> | string | undefined

export class KioskHttpError extends Error {
  readonly status: number
  readonly body: KioskErrorBody

  constructor(status: number, message: string, body?: KioskErrorBody) {
    super(message)
    this.name = 'KioskHttpError'
    this.status = status
    this.body = body
  }
}

export interface KioskRequestOptions {
  method?: 'GET' | 'POST'
  body?: object | null
  bearerToken?: string
}

function parseJsonBody(raw: string): KioskErrorBody {
  if (!raw.trim()) return undefined
  try {
    const value: unknown = JSON.parse(raw)
    if (value && typeof value === 'object') {
      return value as Record<string, unknown>
    }
    return raw
  } catch {
    return raw
  }
}

function extractMessageFromBody(body: KioskErrorBody, status: number): string {
  if (body && typeof body === 'object' && 'message' in body) {
    const msg = body.message
    if (typeof msg === 'string' && msg.trim()) return msg
  }
  return `HTTP ${status}`
}

export async function kioskRequest<T = void>(
  path: string,
  options: KioskRequestOptions = {},
): Promise<T> {
  const headers = new Headers()
  if (options.bearerToken) {
    headers.set('Authorization', `Bearer ${options.bearerToken}`)
  }
  let encodedBody: string | undefined
  if (options.body !== undefined && options.body !== null) {
    headers.set('Content-Type', 'application/json')
    encodedBody = JSON.stringify(options.body)
  }

  const response = await fetch(`${API_BASE_URL}${path}`, {
    method: options.method ?? 'GET',
    credentials: 'include',
    headers,
    body: encodedBody,
  })

  const text = await response.text()
  const parsed = parseJsonBody(text)

  if (!response.ok) {
    throw new KioskHttpError(
      response.status,
      extractMessageFromBody(parsed, response.status),
      parsed,
    )
  }

  return parsed as T
}
