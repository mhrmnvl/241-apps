import type { components } from '@mts241alikhlash/portal-api'

type Schemas = components['schemas']

export type WorkAdmin = Schemas['WorkAdminDto']
export type WorkKind = Schemas['WorkKind']
export type CreateWorkBody = Schemas['CreateWorkRequest']
export type UpdateWorkBody = Schemas['UpdateWorkRequest']
