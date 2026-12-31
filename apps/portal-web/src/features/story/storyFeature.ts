import type { PublishingFeature } from '@/features/publishing'
import { storyApi } from './api/storyApi'
import type { CreateStoryBody, StoryAdmin } from './types'

export const STORY_KEY = ['portal', 'stories'] as const

export const storyFeature: PublishingFeature<StoryAdmin, CreateStoryBody> = {
  api: storyApi,
  queryKey: STORY_KEY,
  noun: 'Cerita',
  permission: 'portal-stories',
  listRoute: 'admin-stories',
  newRoute: 'admin-story-new',
  editRoute: 'admin-story-edit',
}
