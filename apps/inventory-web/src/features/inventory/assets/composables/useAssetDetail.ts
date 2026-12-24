import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { assetService } from '../services/assetService'
import { ASSETS_QUERY_KEY, ASSET_UNITS_QUERY_KEY } from './useAssets'
import type {
  AddUnitsInput,
  CreateAssetInput,
  UpdateAssetInput,
  UpdateUnitInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useAssetMutations() {
  const queryClient = useQueryClient()

  async function invalidateAssets(assetId?: string) {
    const tasks = [
      queryClient.invalidateQueries({ queryKey: ASSETS_QUERY_KEY }),
      queryClient.invalidateQueries({ queryKey: ASSET_UNITS_QUERY_KEY }),
      queryClient.invalidateQueries({
        queryKey: queryKeys.dashboardAssets,
      }),
    ]
    if (assetId) {
      tasks.push(
        queryClient.invalidateQueries({
          queryKey: [...ASSETS_QUERY_KEY, 'detail', assetId],
        }),
      )
    }
    await Promise.all(tasks)
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateAssetInput) => assetService.create(payload),
    onSuccess: async () => {
      toast.success('Data aset baru berhasil ditambahkan.')
      await invalidateAssets()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan data aset.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateAssetInput }) =>
      assetService.update(id, data),
    onSuccess: async (_, variables) => {
      toast.success('Detail aset berhasil diperbarui.')
      await invalidateAssets(variables.id)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui data aset.'))
    },
  })

  const addUnitMutation = useMutation({
    mutationFn: ({ assetId, data }: { assetId: string; data: AddUnitsInput }) =>
      assetService.addUnits(assetId, data),
    onSuccess: async (_, variables) => {
      toast.success('Unit baru berhasil ditambahkan.')
      await invalidateAssets(variables.assetId)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambah unit.'))
    },
  })

  const updateUnitMutation = useMutation({
    mutationFn: ({
      unitId,
      data,
    }: {
      assetId: string
      unitId: string
      data: UpdateUnitInput
    }) => assetService.updateUnit(unitId, data),
    onSuccess: async (_, variables) => {
      toast.success('Unit berhasil diperbarui.')
      await invalidateAssets(variables.assetId)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui unit.'))
    },
  })

  const removeUnitMutation = useMutation({
    mutationFn: ({ unitId }: { assetId: string; unitId: string }) =>
      assetService.removeUnit(unitId),
    onSuccess: async (_, variables) => {
      toast.success('Unit berhasil dihapus.')
      await invalidateAssets(variables.assetId)
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus unit.'))
    },
  })

  return {
    createMutation,
    updateMutation,
    addUnitMutation,
    updateUnitMutation,
    removeUnitMutation,
  }
}

export function useAssetDetail(assetId: Ref<string>) {
  const detailQuery = useQuery({
    queryKey: computed(() => [...ASSETS_QUERY_KEY, 'detail', assetId.value]),
    queryFn: () => assetService.getById(assetId.value),
    enabled: computed(() => assetId.value.length > 0),
  })

  const loadError = computed(() =>
    detailQuery.isError.value
      ? readServiceError(
          detailQuery.error.value,
          'Gagal memuat detail data aset.',
        )
      : null,
  )

  return {
    asset: computed(() => detailQuery.data.value ?? null),
    isPending: detailQuery.isPending,
    isError: detailQuery.isError,
    loadError,
    refetch: detailQuery.refetch,
  }
}
