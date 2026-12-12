import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreatePostInput,
  PinPostInput,
  PostAdminDetail,
  PostAdminSummary,
  PostListQuery,
  PublishPostInput,
  UpdatePostInput,
  VersionInput,
} from '../types'

export const postApi = {
  list(query: PostListQuery) {
    return unwrapPage<PostAdminSummary>(
      portalClient.GET('/portal/posts', {
        params: {
          query: {
            page: query.page,
            limit: query.limit,
            type: query.type,
            status: query.status,
            categoryId: query.categoryId,
            search: query.search || undefined,
            includeDeleted: query.includeDeleted,
          },
        },
      }),
    )
  },

  get(id: string): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.GET('/portal/posts/{id}', { params: { path: { id } } }),
    )
  },

  create(body: CreatePostInput): Promise<PostAdminDetail> {
    return unwrap(portalClient.POST('/portal/posts', { body }))
  },

  update(id: string, body: UpdatePostInput): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.PATCH('/portal/posts/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  publish(id: string, body: PublishPostInput): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.POST('/portal/posts/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: VersionInput): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.POST('/portal/posts/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  archive(id: string, body: VersionInput): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.POST('/portal/posts/{id}/archive', {
        params: { path: { id } },
        body,
      }),
    )
  },

  pin(id: string, body: PinPostInput): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.POST('/portal/posts/{id}/pin', {
        params: { path: { id } },
        body,
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/posts/{id}', { params: { path: { id } } }),
    )
  },

  restore(id: string): Promise<PostAdminDetail> {
    return unwrap(
      portalClient.POST('/portal/posts/{id}/restore', {
        params: { path: { id } },
      }),
    )
  },
}
