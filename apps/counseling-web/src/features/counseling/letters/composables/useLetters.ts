import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { lettersService } from '../services/lettersService'
import type { LetterSortBy, ListLettersQuery } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const SORT_COLUMN_MAP: Record<string, LetterSortBy> = {
  letterDate: 'LETTER_DATE',
  letterNumber: 'LETTER_NUMBER',
  status: 'STATUS',
  createdAt: 'CREATED_AT',
}

export function useLetters() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const letterType = useQueryState(
    'letterType',
    queryEnum(
      [
        'ALL',
        'PARENT_SUMMONS',
        'WARNING_LETTER',
        'STATEMENT_LETTER',
        'DISPENSATION',
        'ATTENDANCE_NOTICE',
      ] as const,
      'ALL',
    ),
  )
  const status = useQueryState(
    'status',
    queryEnum(
      ['ALL', 'DRAFT', 'ISSUED', 'SIGNED_ARCHIVED', 'VOIDED'] as const,
      'ALL',
    ),
  )
  const letterYear = useQueryState('letterYear', queryString('ALL'))
  const studentId = useQueryState('studentId', queryString(''))
  const sort = useQueryState(
    'sort',
    querySort({ id: 'letterDate', desc: true }),
  )

  watch([search, letterType, status, letterYear, studentId, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListLettersQuery>(() => {
    const parsedYear = Number(letterYear.value)
    return {
      page: page.value,
      limit: pageSize.value,
      search: search.value.trim() || undefined,
      letterType: letterType.value === 'ALL' ? undefined : letterType.value,
      status: status.value === 'ALL' ? undefined : status.value,
      letterYear:
        letterYear.value !== 'ALL' && Number.isInteger(parsedYear)
          ? parsedYear
          : undefined,
      studentId: studentId.value.trim() || undefined,
      sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
      sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
    }
  })

  const listQuery = useQuery({
    queryKey: queryKeys.lettersList(queryParams),
    queryFn: () => lettersService.list(queryParams.value),
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => lettersService.remove(id),
    onSuccess: async () => {
      toast.success('Draf surat berhasil dihapus.')
      await queryClient.invalidateQueries({
        queryKey: queryKeys.letters,
      })
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus draf surat.'))
    },
  })

  return {
    page,
    pageSize,
    search,
    letterType,
    status,
    letterYear,
    studentId,
    sort,
    letters: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isPending: listQuery.isPending,
    isError: listQuery.isError,
    refetch: listQuery.refetch,
    deleteMutation,
  }
}
