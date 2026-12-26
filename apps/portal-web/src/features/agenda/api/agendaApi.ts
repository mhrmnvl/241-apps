import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  AgendaAdmin,
  AgendaListQuery,
  AgendaSummary,
  AgendaVersionInput,
  CreateAgendaInput,
  PublicAgendaListQuery,
  PublishAgendaInput,
  UpdateAgendaInput,
} from '../types'

export const agendaApi = {
  list(query: AgendaListQuery) {
    return unwrapPage<AgendaAdmin>(
      portalClient.GET('/portal/agenda', {
        params: {
          query: {
            page: query.page,
            limit: query.limit,
            search: query.search || undefined,
            includeDeleted: query.includeDeleted,
          },
        },
      }),
    )
  },

  get(id: string): Promise<AgendaAdmin> {
    return unwrap(
      portalClient.GET('/portal/agenda/{id}', { params: { path: { id } } }),
    )
  },

  create(body: CreateAgendaInput): Promise<AgendaAdmin> {
    return unwrap(portalClient.POST('/portal/agenda', { body }))
  },

  update(id: string, body: UpdateAgendaInput): Promise<AgendaAdmin> {
    return unwrap(
      portalClient.PATCH('/portal/agenda/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  publish(id: string, body: PublishAgendaInput): Promise<AgendaAdmin> {
    return unwrap(
      portalClient.POST('/portal/agenda/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: AgendaVersionInput): Promise<AgendaAdmin> {
    return unwrap(
      portalClient.POST('/portal/agenda/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  archive(id: string, body: AgendaVersionInput): Promise<AgendaAdmin> {
    return unwrap(
      portalClient.POST('/portal/agenda/{id}/archive', {
        params: { path: { id } },
        body,
      }),
    )
  },

  restore(id: string): Promise<AgendaAdmin> {
    return unwrap(
      portalClient.POST('/portal/agenda/{id}/restore', {
        params: { path: { id } },
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/agenda/{id}', { params: { path: { id } } }),
    )
  },

  listPublic(query: PublicAgendaListQuery) {
    return unwrapPage<AgendaSummary>(
      portalClient.GET('/portal/public/agenda', {
        params: {
          query: {
            scope: query.scope,
            page: query.page,
            limit: query.limit,
          },
        },
      }),
    )
  },

  getPublicBySlug(slug: string): Promise<AgendaSummary> {
    return unwrap(
      portalClient.GET('/portal/public/agenda/{slug}', {
        params: { path: { slug } },
      }),
    )
  },
}
