import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import type {
  CreateCategoryPayload,
  CreateFundPayload,
  UpdateCategoryPayload,
  UpdateFundPayload,
} from '../../shared/types'
import { accountsService } from '../services/accountsService'
import { fundsService } from '../services/fundsService'
import { queryKeys } from '@/shared/queryKeys'

export function useFundsSettings() {
  const queryClient = useQueryClient()
  const selectedFundId: Ref<string | null> = ref(null)

  const fundsQuery = useQuery({
    queryKey: queryKeys.funds,
    queryFn: () => fundsService.listFunds(),
  })

  const accountsQuery = useQuery({
    queryKey: queryKeys.accountsActivePosting,
    queryFn: () =>
      accountsService.listAccounts({ isActive: true, isPosting: true }),
  })

  watch(
    () => fundsQuery.data.value,
    (list) => {
      if (!list || list.length === 0) {
        selectedFundId.value = null
        return
      }
      if (
        selectedFundId.value &&
        !list.some((item) => item.id === selectedFundId.value)
      ) {
        selectedFundId.value = null
      }
    },
    { immediate: true },
  )

  const selectedFund = computed(
    () =>
      fundsQuery.data.value?.find((item) => item.id === selectedFundId.value) ??
      null,
  )

  const categoriesQuery = useQuery({
    queryKey: queryKeys.fundCategories(selectedFundId),
    queryFn: () => fundsService.listCategories(selectedFundId.value!),
    enabled: computed(() => Boolean(selectedFundId.value)),
  })

  async function invalidateFunds() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.funds }),
      queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
    ])
  }

  async function invalidateCategories(fundId: string) {
    await queryClient.invalidateQueries({
      queryKey: queryKeys.fundCategories(fundId),
    })
  }

  const createFundMutation = useMutation({
    mutationFn: (payload: CreateFundPayload) =>
      fundsService.createFund(payload),
    onSuccess: async (created) => {
      toast.success(`Pos "${created.name}" berhasil ditambahkan.`)
      selectedFundId.value = created.id
      await invalidateFunds()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan pos.'))
    },
  })

  const updateFundMutation = useMutation({
    mutationFn: ({ id, payload }: { id: string; payload: UpdateFundPayload }) =>
      fundsService.updateFund(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Pos "${updated.name}" berhasil diperbarui.`)
      await invalidateFunds()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui pos.'))
    },
  })

  const setFundStatusMutation = useMutation({
    mutationFn: ({ id, isActive }: { id: string; isActive: boolean }) =>
      fundsService.setFundStatus(id, isActive),
    onSuccess: async (updated) => {
      toast.success(
        updated.isActive
          ? `Pos "${updated.name}" diaktifkan.`
          : `Pos "${updated.name}" dinonaktifkan.`,
      )
      await invalidateFunds()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengubah status pos.'))
    },
  })

  const removeFundMutation = useMutation({
    mutationFn: (id: string) => fundsService.removeFund(id),
    onSuccess: async () => {
      toast.success('Pos berhasil dihapus.')
      await invalidateFunds()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus pos.'))
    },
  })

  const createCategoryMutation = useMutation({
    mutationFn: ({
      fundId,
      payload,
    }: {
      fundId: string
      payload: CreateCategoryPayload
    }) => fundsService.createCategory(fundId, payload),
    onSuccess: async (created) => {
      toast.success(`Kategori "${created.name}" berhasil ditambahkan.`)
      await invalidateCategories(created.fundId)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan kategori.'))
    },
  })

  const updateCategoryMutation = useMutation({
    mutationFn: ({
      fundId,
      categoryId,
      payload,
    }: {
      fundId: string
      categoryId: string
      payload: UpdateCategoryPayload
    }) => fundsService.updateCategory(fundId, categoryId, payload),
    onSuccess: async (updated) => {
      toast.success(`Kategori "${updated.name}" berhasil diperbarui.`)
      await invalidateCategories(updated.fundId)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui kategori.'))
    },
  })

  const setCategoryStatusMutation = useMutation({
    mutationFn: ({
      fundId,
      categoryId,
      isActive,
    }: {
      fundId: string
      categoryId: string
      isActive: boolean
    }) => fundsService.setCategoryStatus(fundId, categoryId, isActive),
    onSuccess: async (updated) => {
      toast.success(
        updated.isActive
          ? `Kategori "${updated.name}" diaktifkan.`
          : `Kategori "${updated.name}" dinonaktifkan.`,
      )
      await invalidateCategories(updated.fundId)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengubah status kategori.'))
    },
  })

  return {
    funds: computed(() => fundsQuery.data.value ?? []),
    fundsPending: fundsQuery.isPending,
    fundsError: fundsQuery.isError,
    refetchFunds: fundsQuery.refetch,
    accounts: computed(() => accountsQuery.data.value ?? []),
    selectedFundId,
    selectedFund,
    categories: computed(() => categoriesQuery.data.value ?? []),
    categoriesPending: categoriesQuery.isPending,
    categoriesError: categoriesQuery.isError,
    refetchCategories: categoriesQuery.refetch,
    createFundMutation,
    updateFundMutation,
    setFundStatusMutation,
    removeFundMutation,
    createCategoryMutation,
    updateCategoryMutation,
    setCategoryStatusMutation,
  }
}
