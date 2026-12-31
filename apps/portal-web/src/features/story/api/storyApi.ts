import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  PublishBody,
  PublishingListQuery,
  VersionBody,
} from '@/features/publishing'
import type {
  CreateStoryBody,
  StoryAdmin,
  StoryKind,
  UpdateStoryBody,
} from '../types'

export const storyApi = {
  list(query: PublishingListQuery & { kind?: StoryKind }) {
    return unwrapPage<StoryAdmin>(
      portalClient.GET('/portal/stories', { params: { query } }),
    )
  },

  get(id: string): Promise<StoryAdmin> {
    return unwrap(
      portalClient.GET('/portal/stories/{id}', { params: { path: { id } } }),
    )
  },

  create(body: CreateStoryBody): Promise<StoryAdmin> {
    return unwrap(portalClient.POST('/portal/stories', { body }))
  },

  update(id: string, body: UpdateStoryBody): Promise<StoryAdmin> {
    return unwrap(
      portalClient.PATCH('/portal/stories/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  publish(id: string, body: PublishBody): Promise<StoryAdmin> {
    return unwrap(
      portalClient.POST('/portal/stories/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: VersionBody): Promise<StoryAdmin> {
    return unwrap(
      portalClient.POST('/portal/stories/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  archive(id: string, body: VersionBody): Promise<StoryAdmin> {
    return unwrap(
      portalClient.POST('/portal/stories/{id}/archive', {
        params: { path: { id } },
        body,
      }),
    )
  },

  restore(id: string): Promise<StoryAdmin> {
    return unwrap(
      portalClient.POST('/portal/stories/{id}/restore', {
        params: { path: { id } },
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/stories/{id}', { params: { path: { id } } }),
    )
  },
}
