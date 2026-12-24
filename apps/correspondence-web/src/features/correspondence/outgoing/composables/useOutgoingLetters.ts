import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  type QueryCodec,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { settingsService } from '@/features/correspondence/settings/services/settingsService'
import { templatesService } from '@/features/correspondence/templates/services/templatesService'
import { outgoingService } from '../services/outgoingService'
import type {
  ListOutgoingLettersQuery,
  OutgoingLetterSortField,
  OutgoingLetterStatus,
} from '../types'
import { downloadLetterArchiveWithToast } from './downloadArchive'
import { useOutgoingMutations } from './useOutgoingMutations'

const STATUS_FILTER_VALUES = [
  'ALL',
  'DRAFT',
  'RESERVED',
  'ISSUED',
  'VOID',
] as const

const yearCodec: QueryCodec<number | 'ALL'> = {
  defaultValue: 'ALL',
  parse: (raw) => {
    if (!raw || !/^\d{4}$/.test(raw)) return 'ALL'
    const parsed = Number(raw)
    return parsed >= 2000 && parsed <= 2100 ? parsed : 'ALL'
  },
  serialize: (value) => (value === 'ALL' ? undefined : String(value)),
}

function resolveSortField(id: string | undefined): OutgoingLetterSortField {
  if (id === 'letterNumber' || id === 'createdAt' || id === 'letterDate') {
    return id
  }
  return 'letterDate'
}

export function useOutgoingLetters() {
  const { hasPermission } = useAuthSession()
  const mutations = useOutgoingMutations()

  const currentYear = currentYearWib()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const yearFilter = useQueryState('year', yearCodec)
  const categoryFilter = useQueryState('categoryId', queryString('ALL'))
  const statusFilter = useQueryState(
    'status',
    queryEnum(STATUS_FILTER_VALUES, 'ALL'),
  )
  const search = useQueryState('search', queryString(''))
  const sort = useQueryState(
    'sort',
    querySort({ id: 'letterDate', desc: true }),
  )

  const yearOptions = computed(() =>
    [
      ...new Set([
        currentYear - 2,
        currentYear - 1,
        currentYear,
        currentYear + 1,
      ]),
    ].sort((left, right) => right - left),
  )

  const canCreate = computed(() =>
    hasPermission('correspondence-letters.create'),
  )
  const canUpdate = computed(() =>
    hasPermission('correspondence-letters.update'),
  )
  const canDelete = computed(() =>
    hasPermission('correspondence-letters.delete'),
  )
  const canVoid = computed(() => hasPermission('correspondence-letters.void'))

  const listQueryParams = computed<ListOutgoingLettersQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    year: yearFilter.value === 'ALL' ? undefined : yearFilter.value,
    categoryId:
      categoryFilter.value === 'ALL' ? undefined : categoryFilter.value,
    status: statusFilter.value === 'ALL' ? undefined : statusFilter.value,
    search: search.value.trim() || undefined,
    sortBy: sort.value ? resolveSortField(sort.value.id) : 'letterDate',
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : 'desc',
  }))

  const lettersQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'outgoing-letters',
      listQueryParams.value,
    ]),
    queryFn: () => outgoingService.list(listQueryParams.value),
  })

  const categoriesQuery = useQuery({
    queryKey: ['correspondence', 'categories', 'outgoing'],
    queryFn: () => templatesService.listCategories({ includeInactive: true }),
  })

  const settingQuery = useQuery({
    queryKey: ['correspondence', 'settings'],
    queryFn: () => settingsService.getSetting(),
  })

  return {
    canCreate,
    canUpdate,
    canDelete,
    canVoid,
    page,
    pageSize,
    yearFilter,
    yearOptions,
    categoryFilter,
    statusFilter,
    search,
    sort,
    setPage: (next: number) => {
      page.value = next
    },
    setPageSize: (next: number) => {
      pageSize.value = next
      page.value = 1
    },
    setYearFilter: (next: number | 'ALL') => {
      yearFilter.value = next
      page.value = 1
    },
    setCategoryFilter: (next: string) => {
      categoryFilter.value = next
      page.value = 1
    },
    setStatusFilter: (next: 'ALL' | OutgoingLetterStatus) => {
      statusFilter.value = next
      page.value = 1
    },
    setSearch: (next: string) => {
      search.value = next
      page.value = 1
    },
    setSort: (next: { id: string; desc: boolean } | null) => {
      sort.value = next
      page.value = 1
    },
    resetFilters: () => {
      yearFilter.value = 'ALL'
      categoryFilter.value = 'ALL'
      statusFilter.value = 'ALL'
      search.value = ''
      page.value = 1
    },
    letters: computed(() => lettersQuery.data.value?.data ?? []),
    meta: computed(
      () =>
        lettersQuery.data.value?.meta ?? {
          total: 0,
          page: 1,
          limit: pageSize.value,
        },
    ),
    isLoading: lettersQuery.isPending,
    isError: lettersQuery.isError,
    refetch: lettersQuery.refetch,
    categories: computed(() => categoriesQuery.data.value ?? []),
    setting: settingQuery.data,
    ...mutations,
    downloadArchive: downloadLetterArchiveWithToast,
  }
}
