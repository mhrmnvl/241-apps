import type { Client } from 'openapi-fetch'
import type { PaginationMeta } from '../types/api'
import {
  API_BASE_URL,
  getAccessToken,
  handleRefreshFailure,
  refreshAccessToken,
} from './auth-session'
import { addErrorSentences, type ErrorSentences } from './error-sentences'
import { ServiceRequestError } from './request-error'
import type { ServiceErrorBody } from './request-error'

export { ServiceRequestError }
export type { ServiceErrorBody }

export interface ApiClientOptions {
  baseUrl: string
  fetch?: typeof globalThis.fetch
  headers?: HeadersInit
}

type Result<T> = Promise<{
  data?: T
  error?: unknown
  response: Response
}>

const SIGN_IN_PATHS =
  /\/(auth\/(login|refresh|forgot-password|reset-password)|sso\/(login|exchange))$/

function startsSession(url: string): boolean {
  return SIGN_IN_PATHS.test(new URL(url, 'http://localhost').pathname)
}

export function createServiceClient<Paths extends object>(
  create: (options: ApiClientOptions) => Client<Paths>,
  sentences: ErrorSentences = {},
): Client<Paths> {
  addErrorSentences(sentences)
  const clones = new Map<string, Request>()
  const client = create({ baseUrl: API_BASE_URL })

  client.use({
    onRequest({ request: original, id }) {
      const request = new Request(original, { credentials: 'include' })
      const token = getAccessToken()
      if (token) request.headers.set('Authorization', `Bearer ${token}`)
      clones.set(id, request.clone())
      return request
    },
    async onResponse({ request, response, id, options }) {
      const retry = clones.get(id)
      clones.delete(id)
      if (response.status !== 401 || !retry || startsSession(request.url)) {
        return response
      }
      let token: string
      try {
        token = await refreshAccessToken()
      } catch (error) {
        handleRefreshFailure(error)
        return response
      }
      retry.headers.set('Authorization', `Bearer ${token}`)
      return options.fetch(retry)
    },
    onError({ id }) {
      clones.delete(id)
    },
  })

  return client
}

async function settle<T>(result: Result<T>): Promise<T | undefined> {
  let outcome: Awaited<Result<T>>
  try {
    outcome = await result
  } catch (error) {
    if (error instanceof ServiceRequestError) throw error
    const message = error instanceof Error ? error.message : 'Network Error'
    const wrapped = new ServiceRequestError(0, { message }, 'ERR_NETWORK')
    wrapped.cause = error
    throw wrapped
  }
  const { data, error, response } = outcome
  if (!response.ok) {
    const body: ServiceErrorBody =
      error && typeof error === 'object' ? error : {}
    throw new ServiceRequestError(response.status, body)
  }
  return data
}

export async function unwrap<T>(result: Result<{ data?: T }>): Promise<T> {
  return (await settle(result))?.data as T
}

export async function unwrapPage<
  T,
  M extends Partial<PaginationMeta> = Partial<PaginationMeta>,
>(
  result: Result<{ data?: T[]; meta?: M }>,
): Promise<{ data: T[]; meta: PaginationMeta & M }> {
  const body = await settle(result)
  return {
    data: body?.data ?? [],
    meta: { total: 0, page: 1, limit: 0, ...body?.meta } as PaginationMeta & M,
  }
}

export async function unwrapBlob(result: Result<Blob>): Promise<Blob> {
  return (await settle(result))!
}
