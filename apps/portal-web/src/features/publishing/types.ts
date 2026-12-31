import type { Ref } from 'vue'
import type { components } from '@mts241alikhlash/portal-api'

type Schemas = components['schemas']

export type ContentStatus = Schemas['ContentStatus']
export type PublishBody = Schemas['PublishContentRequest']
export type VersionBody = Schemas['ContentVersionRequest']
export type PublishableItem = Schemas['PublicationDto'] & { id: string }

export interface PublishingPage<Item> {
  data: Item[]
  meta: { total: number }
}

export interface PublishingListQuery {
  page: number
  limit: number
  status?: ContentStatus
  includeDeleted: boolean
}

export interface PublishingApi<Item extends PublishableItem, Body> {
  get: (id: string) => Promise<Item>
  create: (body: Body) => Promise<Item>
  update: (id: string, body: Body & VersionBody) => Promise<Item>
  publish: (id: string, body: PublishBody) => Promise<Item>
  unpublish: (id: string, body: VersionBody) => Promise<Item>
  archive: (id: string, body: VersionBody) => Promise<Item>
  restore: (id: string) => Promise<Item>
  remove: (id: string) => Promise<void>
}

export interface PublishingFeature<Item extends PublishableItem, Body> {
  api: PublishingApi<Item, Body>
  queryKey: readonly string[]
  noun: string
  permission: string
  listRoute: string
  newRoute: string
  editRoute: string
}

export interface PublishingFormState {
  feature: { noun: string; listRoute: string }
  isUnavailable: Ref<boolean>
  isDirty: Ref<boolean>
  hasConflict: Ref<boolean>
  isEdit: Ref<boolean>
  isBusy: Ref<boolean>
  status: Ref<ContentStatus>
  canPublish: Ref<boolean>
  save: (andPublish?: boolean) => Promise<void>
  unpublish: () => Promise<void>
  reload: () => Promise<void>
}
