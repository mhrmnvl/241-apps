import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  PublishBody,
  PublishingListQuery,
  VersionBody,
} from '@/features/publishing'
import type {
  CreateWorkBody,
  WorkAdmin,
  WorkKind,
  UpdateWorkBody,
} from '../types'

export const workApi = {
  list(query: PublishingListQuery & { kind?: WorkKind }) {
    return unwrapPage<WorkAdmin>(
      portalClient.GET('/portal/works', { params: { query } }),
    )
  },

  get(id: string): Promise<WorkAdmin> {
    return unwrap(
      portalClient.GET('/portal/works/{id}', { params: { path: { id } } }),
    )
  },

  create(body: CreateWorkBody): Promise<WorkAdmin> {
    return unwrap(portalClient.POST('/portal/works', { body }))
  },

  update(id: string, body: UpdateWorkBody): Promise<WorkAdmin> {
    return unwrap(
      portalClient.PATCH('/portal/works/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  publish(id: string, body: PublishBody): Promise<WorkAdmin> {
    return unwrap(
      portalClient.POST('/portal/works/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: VersionBody): Promise<WorkAdmin> {
    return unwrap(
      portalClient.POST('/portal/works/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  archive(id: string, body: VersionBody): Promise<WorkAdmin> {
    return unwrap(
      portalClient.POST('/portal/works/{id}/archive', {
        params: { path: { id } },
        body,
      }),
    )
  },

  restore(id: string): Promise<WorkAdmin> {
    return unwrap(
      portalClient.POST('/portal/works/{id}/restore', {
        params: { path: { id } },
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/works/{id}', { params: { path: { id } } }),
    )
  },
}
