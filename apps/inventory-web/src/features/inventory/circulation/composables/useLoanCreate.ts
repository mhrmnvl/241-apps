import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onScopeDispose, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { usePersistentSelection } from '@/shared/selection'
import { assetApi } from '../../assets/api/assetApi'
import {
  ASSETS_QUERY_KEY,
  ASSET_UNITS_QUERY_KEY,
} from '../../assets/composables/useAssets'
import type { InventoryAssetUnit } from '../../assets/types'
import { circulationService } from '../services/circulationService'
import { HISTORIES_QUERY_KEY, LOANS_QUERY_KEY } from './useLoans'
import type { CreateLoanInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useLoanCreate() {
  const queryClient = useQueryClient()
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const search = ref('')
  const debouncedSearch = ref('')

  let timer: ReturnType<typeof setTimeout> | undefined
  watch(search, (value) => {
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => {
      debouncedSearch.value = value
    }, 350)
  })
  onScopeDispose(() => {
    if (timer) clearTimeout(timer)
  })

  watch([debouncedSearch, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed(() => ({
    page: page.value,
    limit: pageSize.value,
    lendable: true,
    search: debouncedSearch.value.trim() || undefined,
  }))

  const unitsQuery = useQuery({
    queryKey: computed(() => [
      ...ASSET_UNITS_QUERY_KEY,
      'lendable',
      queryParams.value,
    ]),
    queryFn: () => assetApi.listUnits(queryParams.value),
  })

  const selection = usePersistentSelection<InventoryAssetUnit>()

  const createMutation = useMutation({
    mutationFn: (payload: CreateLoanInput) =>
      circulationService.createLoan(payload),
    onSuccess: async () => {
      toast.success('Pengajuan peminjaman berhasil dikirim.')
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: LOANS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: HISTORIES_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSETS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSET_UNITS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: queryKeys.approvals }),
        queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
      ])
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengajukan peminjaman.'))
    },
  })

  const units = computed(() => unitsQuery.data.value?.data ?? [])
  const totalItems = computed(() => unitsQuery.data.value?.meta.total ?? 0)
  const loadError = computed(() =>
    unitsQuery.isError.value
      ? readServiceError(
          unitsQuery.error.value,
          'Gagal memuat daftar unit tersedia. Pastikan akun Anda memiliki izin membaca data aset.',
        )
      : null,
  )

  return {
    page,
    pageSize,
    search,
    units,
    totalItems,
    isPending: unitsQuery.isPending,
    loadError,
    refetch: unitsQuery.refetch,
    selection,
    createMutation,
  }
}
