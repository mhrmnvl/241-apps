export interface ServiceErrorBody {
  statusCode?: number
  message?: string | string[]
  code?: string | null
  data?: unknown
}

export class ServiceRequestError extends Error {
  readonly code?: string
  readonly response: { status: number; data: ServiceErrorBody }

  constructor(status: number, data: ServiceErrorBody, code?: string) {
    const message = Array.isArray(data.message)
      ? data.message.join(', ')
      : (data.message ?? `Request failed with status ${status}`)
    super(message)
    this.name = 'ServiceRequestError'
    this.code = code ?? data.code ?? undefined
    this.response = { status, data }
  }
}
