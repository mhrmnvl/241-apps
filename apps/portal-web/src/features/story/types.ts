import type { components } from '@mts241alikhlash/portal-api'

type Schemas = components['schemas']

export type StoryAdmin = Schemas['StoryAdminDto']
export type StoryKind = Schemas['StoryKind']
export type CreateStoryBody = Schemas['CreateStoryRequest']
export type UpdateStoryBody = Schemas['UpdateStoryRequest']
