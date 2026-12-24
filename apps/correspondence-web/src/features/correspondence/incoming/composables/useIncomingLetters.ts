import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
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
import { incomingService } from '../services/incomingService'
import type {
  CreateIncomingLetterPayload,
  IncomingLetterSortField,
  ListIncomingLettersQuery,
  UpdateIncomingLetterPayload,
} from '../types'
import {
  downloadIncomingFileWithToast,
  saveIncomingWithOptionalScan,
} from './incomingFileActions'

const URGENCY_FILTER_VALUES = ['ALL', 'NORMAL', 'IMPORTANT', 'URGENT'] as const
const DISPOSITION_FILTER_VALUES = [
  'ALL',
  'NONE',
  'PENDING',
  'IN_PROGRESS',
  'DONE',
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

function resolveSortField(id: string | undefined): IncomingLetterSortField {
  if (
    id === 'agendaNumber' ||
    id === 'letterDate' ||
    id === 'createdAt' ||
    id === 'receivedDate'
  ) {
    return id
  }
  return 'receivedDate'
}

export function useIncomingLetters() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const currentYear = currentYearWib()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const yearFilter = useQueryState('year', yearCodec)
  const urgencyFilter = useQueryState(
    'urgency',
    queryEnum(URGENCY_FILTER_VALUES, 'ALL'),
  )
  const dispositionStatusFilter = useQueryState(
    'dispositionStatus',
    queryEnum(DISPOSITION_FILTER_VALUES, 'ALL'),
  )
  const search = useQueryState('search', queryString(''))
  const sort = useQueryState(
    'sort',
    querySort({ id: 'receivedDate', desc: true }),
  )

  const yearOptions = computed(() => [
    currentYear + 1,
    currentYear,
    currentYear - 1,
    currentYear - 2,
  ])

  const canCreate = computed(() =>
    hasPermission('correspondence-incoming.create'),
  )
  const canUpdate = computed(() =>
    hasPermission('correspondence-incoming.update'),
  )
  const canDelete = computed(() =>
    hasPermission('correspondence-incoming.delete'),
  )

  const listQueryParams = computed<ListIncomingLettersQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    year: yearFilter.value === 'ALL' ? undefined : yearFilter.value,
    urgency: urgencyFilter.value === 'ALL' ? undefined : urgencyFilter.value,
    dispositionStatus:
      dispositionStatusFilter.value === 'ALL'
        ? undefined
        : dispositionStatusFilter.value,
    search: search.value.trim() || undefined,
    sortBy: sort.value ? resolveSortField(sort.value.id) : 'receivedDate',
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : 'desc',
  }))

  const lettersQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'incoming-letters',
      listQueryParams.value,
    ]),
    queryFn: () => incomingService.list(listQueryParams.value),
  })

  function invalidateIncoming(letterId?: string): void {
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'incoming-letters'],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'dashboard'],
    })
    if (letterId) {
      void queryClient.invalidateQueries({
        queryKey: ['correspondence', 'incoming-letter', letterId],
      })
    }
  }

  function withPageReset<T>(target: Ref<T>): (next: T) => void {
    return (next) => {
      target.value = next
      page.value = 1
    }
  }

  const createMutation = useMutation({
    mutationFn: (input: {
      payload: CreateIncomingLetterPayload
      file: File | null
    }) =>
      saveIncomingWithOptionalScan(
        () => incomingService.create(input.payload),
        input.file,
        'Surat masuk sudah tercatat, tetapi unggah berkas scan gagal. Klik Simpan untuk mengunggah ulang.',
      ),
    onSuccess: (result) => invalidateIncoming(result.letter.id),
  })

  const updateMutation = useMutation({
    mutationFn: (input: {
      id: string
      payload: UpdateIncomingLetterPayload
      file: File | null
    }) =>
      saveIncomingWithOptionalScan(
        () => incomingService.update(input.id, input.payload),
        input.file,
        'Data surat masuk tersimpan, tetapi unggah berkas scan gagal. Silakan coba lagi.',
      ),
    onSuccess: (result) => invalidateIncoming(result.letter.id),
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => incomingService.remove(id),
    onSuccess: (_result, id) => {
      invalidateIncoming(id)
      toast.success('Surat masuk berhasil dihapus.')
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus surat masuk.'))
    },
  })

  return {
    canCreate,
    canUpdate,
    canDelete,
    page,
    pageSize,
    yearFilter,
    yearOptions,
    urgencyFilter,
    dispositionStatusFilter,
    search,
    sort,
    setPage: (next: number) => {
      page.value = next
    },
    setPageSize: withPageReset(pageSize),
    setYearFilter: withPageReset(yearFilter),
    setUrgencyFilter: withPageReset(urgencyFilter),
    setDispositionStatusFilter: withPageReset(dispositionStatusFilter),
    setSearch: withPageReset(search),
    setSort: withPageReset(sort),
    resetFilters: () => {
      yearFilter.value = 'ALL'
      urgencyFilter.value = 'ALL'
      dispositionStatusFilter.value = 'ALL'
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
    createMutation,
    updateMutation,
    deleteMutation,
    downloadFile: downloadIncomingFileWithToast,
  }
}
