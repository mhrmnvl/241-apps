import type { PublishingFeature } from '@/features/publishing'
import { workApi } from './api/workApi'
import type { CreateWorkBody, WorkAdmin } from './types'

export const WORK_KEY = ['portal', 'works'] as const

export const workFeature: PublishingFeature<WorkAdmin, CreateWorkBody> = {
  api: workApi,
  queryKey: WORK_KEY,
  noun: 'Karya',
  permission: 'portal-works',
  listRoute: 'admin-works',
  newRoute: 'admin-work-new',
  editRoute: 'admin-work-edit',
}
