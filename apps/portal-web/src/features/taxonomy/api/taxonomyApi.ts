import { portalClient, unwrap } from '@/shared/api/clients'
import type {
  CreateCategoryInput,
  CreateTagInput,
  PostCategory,
  PostTag,
  PublicPostCategory,
  UpdateCategoryInput,
  UpdateTagInput,
} from '../types'

export const taxonomyApi = {
  listCategories(): Promise<PostCategory[]> {
    return unwrap(portalClient.GET('/portal/categories'))
  },

  listPublicCategories(): Promise<PublicPostCategory[]> {
    return unwrap(portalClient.GET('/portal/public/categories'))
  },

  createCategory(body: CreateCategoryInput): Promise<PostCategory> {
    return unwrap(portalClient.POST('/portal/categories', { body }))
  },

  updateCategory(id: string, body: UpdateCategoryInput): Promise<PostCategory> {
    return unwrap(
      portalClient.PATCH('/portal/categories/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  async deleteCategory(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/categories/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listTags(search?: string): Promise<PostTag[]> {
    const trimmed = search?.trim()
    return unwrap(
      portalClient.GET('/portal/tags', {
        params: trimmed ? { query: { search: trimmed } } : {},
      }),
    )
  },

  listPublicTags(): Promise<PostTag[]> {
    return unwrap(portalClient.GET('/portal/public/tags'))
  },

  createTag(body: CreateTagInput): Promise<PostTag> {
    return unwrap(portalClient.POST('/portal/tags', { body }))
  },

  updateTag(id: string, body: UpdateTagInput): Promise<PostTag> {
    return unwrap(
      portalClient.PATCH('/portal/tags/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  async deleteTag(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/tags/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
