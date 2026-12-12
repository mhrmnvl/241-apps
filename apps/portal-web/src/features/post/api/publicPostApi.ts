import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  PostDetail,
  PostSummary,
  PublicPostListQuery,
  PublicPostTypeSlug,
} from '../types'

export const publicPostApi = {
  list(query: PublicPostListQuery) {
    return unwrapPage<PostSummary>(
      portalClient.GET('/portal/public/posts', {
        params: {
          query: {
            type: query.type,
            page: query.page,
            limit: query.limit,
            categorySlug: query.categorySlug || undefined,
            tagSlug: query.tagSlug || undefined,
            search: query.search || undefined,
            scope: query.scope,
          },
        },
      }),
    )
  },

  getBySlug(type: PublicPostTypeSlug, slug: string): Promise<PostDetail> {
    return unwrap(
      portalClient.GET('/portal/public/posts/{type}/{slug}', {
        params: { path: { type, slug } },
      }),
    )
  },

  getRelated(type: PublicPostTypeSlug, slug: string): Promise<PostSummary[]> {
    return unwrap(
      portalClient.GET('/portal/public/posts/{type}/{slug}/related', {
        params: { path: { type, slug } },
      }),
    )
  },
}
