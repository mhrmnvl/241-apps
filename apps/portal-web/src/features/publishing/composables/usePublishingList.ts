import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import type { TableColumn } from '@mts241alikhlash/ui'
import {
  queryBoolean,
  queryEnum,
  queryInt,
  queryPageSize,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { createPublishingColumns } from '../components/publishingColumns'
import type {
  PublishableItem,
  PublishingFeature,
  PublishingListQuery,
  PublishingPage,
} from '../types'
import { usePublishingMutations } from './usePublishingMutations'

interface PublishingListOptions<Item extends PublishableItem, Body> {
  feature: PublishingFeature<Item, Body>
  columns: TableColumn<Item>[]
  describe: (item: Item) => string
  load: (query: PublishingListQuery) => Promise<PublishingPage<Item>>
  filterKey?: () => string
}

export function usePublishingList<Item extends PublishableItem, Body>({
  feature,
  columns,
  describe,
  load,
  filterKey = () => '',
}: PublishingListOptions<Item, Body>) {
  const router = useRouter()
  const { can } = useRoleGuard()
  const mutations = usePublishingMutations(feature)

  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const status = useQueryState(
    'status',
    queryEnum(['', 'DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED'], ''),
  )
  const includeDeleted = useQueryState('includeDeleted', queryBoolean(false))

  const query = computed(() => ({
    page: page.value,
    limit: pageSize.value,
    status: status.value || undefined,
    includeDeleted: includeDeleted.value,
  }))
  const list = useQuery({
    queryKey: computed(() => [
      ...feature.queryKey,
      'list',
      query.value,
      filterKey(),
    ]),
    queryFn: () => load(query.value),
  })

  const allColumns = computed(() => [
    ...columns,
    ...createPublishingColumns<Item>({
      noun: feature.noun,
      describe,
      canUpdate: can(`${feature.permission}.update`),
      canPublish: can(`${feature.permission}.publish`),
      canDelete: can(`${feature.permission}.delete`),
      onEdit: ({ id }) =>
        void router.push({ name: feature.editRoute, params: { id } }),
      onPublish: (item) => mutations.publish.mutate(item),
      onUnpublish: (item) => mutations.unpublish.mutate(item),
      onArchive: (item) => mutations.archive.mutate(item),
      onRestore: (item) => mutations.restore.mutate(item),
      onDelete: (item) => mutations.remove.mutateAsync(item),
    }),
  ])

  return {
    feature,
    page,
    pageSize,
    status,
    includeDeleted,
    query: list,
    columns: allColumns,
    items: computed(() => list.data.value?.data ?? []),
    total: computed(() => list.data.value?.meta.total ?? 0),
    canCreate: computed(() => can(`${feature.permission}.create`)),
  }
}
