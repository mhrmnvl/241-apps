import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateReferenceListPayload,
  ReferenceList,
  ReferenceListItem,
  ReferenceListPath,
  UpdateReferenceListPayload,
} from '../lists'

interface ReferenceListEndpoint {
  page: (
    page: number,
    limit: number,
  ) => Promise<{ data: ReferenceListItem[]; meta: { total: number } }>
  create: (body: CreateReferenceListPayload) => Promise<ReferenceListItem>
  update: (
    id: string,
    body: UpdateReferenceListPayload,
  ) => Promise<ReferenceListItem>
  remove: (id: string) => Promise<void>
}

const api = academicClient
const q = (page: number, limit: number) => ({
  params: { query: { page, limit } },
})
const p = (id: string) => ({ params: { path: { id } } })
const pb = (id: string, body: UpdateReferenceListPayload) => ({
  params: { path: { id } },
  body,
})

const ENDPOINTS: Record<ReferenceListPath, ReferenceListEndpoint> = {
  occupations: {
    page: (pg, lm) => unwrapPage(api.GET('/occupations', q(pg, lm))),
    create: (body) => unwrap(api.POST('/occupations', { body })),
    update: (id, b) => unwrap(api.PATCH('/occupations/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/occupations/{id}', p(id))),
  },
  educations: {
    page: (pg, lm) => unwrapPage(api.GET('/educations', q(pg, lm))),
    create: (body) => unwrap(api.POST('/educations', { body })),
    update: (id, b) => unwrap(api.PATCH('/educations/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/educations/{id}', p(id))),
  },
  'income-ranges': {
    page: (pg, lm) => unwrapPage(api.GET('/income-ranges', q(pg, lm))),
    create: (body) => unwrap(api.POST('/income-ranges', { body })),
    update: (id, b) => unwrap(api.PATCH('/income-ranges/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/income-ranges/{id}', p(id))),
  },
  'financing-sources': {
    page: (pg, lm) => unwrapPage(api.GET('/financing-sources', q(pg, lm))),
    create: (body) => unwrap(api.POST('/financing-sources', { body })),
    update: (id, b) => unwrap(api.PATCH('/financing-sources/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/financing-sources/{id}', p(id))),
  },
  'disability-types': {
    page: (pg, lm) => unwrapPage(api.GET('/disability-types', q(pg, lm))),
    create: (body) => unwrap(api.POST('/disability-types', { body })),
    update: (id, b) => unwrap(api.PATCH('/disability-types/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/disability-types/{id}', p(id))),
  },
  'special-needs': {
    page: (pg, lm) => unwrapPage(api.GET('/special-needs', q(pg, lm))),
    create: (body) => unwrap(api.POST('/special-needs', { body })),
    update: (id, b) => unwrap(api.PATCH('/special-needs/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/special-needs/{id}', p(id))),
  },
  'student-residences': {
    page: (pg, lm) => unwrapPage(api.GET('/student-residences', q(pg, lm))),
    create: (body) => unwrap(api.POST('/student-residences', { body })),
    update: (id, b) => unwrap(api.PATCH('/student-residences/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/student-residences/{id}', p(id))),
  },
  'parent-residences': {
    page: (pg, lm) => unwrapPage(api.GET('/parent-residences', q(pg, lm))),
    create: (body) => unwrap(api.POST('/parent-residences', { body })),
    update: (id, b) => unwrap(api.PATCH('/parent-residences/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/parent-residences/{id}', p(id))),
  },
  transportations: {
    page: (pg, lm) => unwrapPage(api.GET('/transportations', q(pg, lm))),
    create: (body) => unwrap(api.POST('/transportations', { body })),
    update: (id, b) => unwrap(api.PATCH('/transportations/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/transportations/{id}', p(id))),
  },
  'travel-distances': {
    page: (pg, lm) => unwrapPage(api.GET('/travel-distances', q(pg, lm))),
    create: (body) => unwrap(api.POST('/travel-distances', { body })),
    update: (id, b) => unwrap(api.PATCH('/travel-distances/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/travel-distances/{id}', p(id))),
  },
  'travel-times': {
    page: (pg, lm) => unwrapPage(api.GET('/travel-times', q(pg, lm))),
    create: (body) => unwrap(api.POST('/travel-times', { body })),
    update: (id, b) => unwrap(api.PATCH('/travel-times/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/travel-times/{id}', p(id))),
  },
  'parent-life-statuses': {
    page: (pg, lm) => unwrapPage(api.GET('/parent-life-statuses', q(pg, lm))),
    create: (body) => unwrap(api.POST('/parent-life-statuses', { body })),
    update: (id, b) =>
      unwrap(api.PATCH('/parent-life-statuses/{id}', pb(id, b))),
    remove: (id) =>
      unwrap<void>(api.DELETE('/parent-life-statuses/{id}', p(id))),
  },
  domiciles: {
    page: (pg, lm) => unwrapPage(api.GET('/domiciles', q(pg, lm))),
    create: (body) => unwrap(api.POST('/domiciles', { body })),
    update: (id, b) => unwrap(api.PATCH('/domiciles/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/domiciles/{id}', p(id))),
  },
  'scholarship-categories': {
    page: (pg, lm) => unwrapPage(api.GET('/scholarship-categories', q(pg, lm))),
    create: (body) => unwrap(api.POST('/scholarship-categories', { body })),
    update: (id, b) =>
      unwrap(api.PATCH('/scholarship-categories/{id}', pb(id, b))),
    remove: (id) =>
      unwrap<void>(api.DELETE('/scholarship-categories/{id}', p(id))),
  },
  'scholarship-provider-types': {
    page: (pg, lm) =>
      unwrapPage(api.GET('/scholarship-provider-types', q(pg, lm))),
    create: (body) => unwrap(api.POST('/scholarship-provider-types', { body })),
    update: (id, b) =>
      unwrap(api.PATCH('/scholarship-provider-types/{id}', pb(id, b))),
    remove: (id) =>
      unwrap<void>(api.DELETE('/scholarship-provider-types/{id}', p(id))),
  },
  'competition-fields': {
    page: (pg, lm) => unwrapPage(api.GET('/competition-fields', q(pg, lm))),
    create: (body) => unwrap(api.POST('/competition-fields', { body })),
    update: (id, b) => unwrap(api.PATCH('/competition-fields/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/competition-fields/{id}', p(id))),
  },
  'competition-levels': {
    page: (pg, lm) => unwrapPage(api.GET('/competition-levels', q(pg, lm))),
    create: (body) => unwrap(api.POST('/competition-levels', { body })),
    update: (id, b) => unwrap(api.PATCH('/competition-levels/{id}', pb(id, b))),
    remove: (id) => unwrap<void>(api.DELETE('/competition-levels/{id}', p(id))),
  },
}

export const referenceListApi = {
  list: (list: ReferenceList): Promise<ReferenceListItem[]> =>
    fetchAllPages((page, limit) => ENDPOINTS[list.path].page(page, limit)),

  create: (
    list: ReferenceList,
    body: CreateReferenceListPayload,
  ): Promise<ReferenceListItem> => ENDPOINTS[list.path].create(body),

  update: (
    list: ReferenceList,
    id: string,
    body: UpdateReferenceListPayload,
  ): Promise<ReferenceListItem> => ENDPOINTS[list.path].update(id, body),

  remove: (list: ReferenceList, id: string): Promise<void> =>
    ENDPOINTS[list.path].remove(id),
}
