import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import { createWave, deleteWave, listWaves, updateWave } from '../api/waveApi'
import type { WaveFormPayload, WaveListQuery } from '../types'

export function useWaveList(queryParams: ComputedRef<WaveListQuery>) {
  const queryClient = useQueryClient()

  const wavesQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.waves.list({
        academicYearId: queryParams.value.academicYearId,
        isActive: queryParams.value.isActive,
        search: queryParams.value.search,
        page: queryParams.value.page,
        limit: queryParams.value.limit,
      }),
    ),
    queryFn: () => listWaves(queryParams.value),
  })

  async function invalidate(): Promise<void> {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: admissionKeys.waves.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.public.activeWaves(),
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.stats.all }),
    ])
  }

  const saveMutation = useMutation({
    mutationFn: async (input: {
      id: string | null
      payload: WaveFormPayload
    }) => {
      if (input.id) {
        return updateWave(input.id, {
          code: input.payload.code,
          name: input.payload.name,
          startDate: input.payload.startDate,
          endDate: input.payload.endDate,
          quota: input.payload.quota,
          registrationFee: input.payload.registrationFee,
          description: input.payload.description,
          isActive: input.payload.isActive,
        })
      }
      return createWave({
        code: input.payload.code,
        name: input.payload.name,
        academicYearId: input.payload.academicYearId,
        startDate: input.payload.startDate,
        endDate: input.payload.endDate,
        quota: input.payload.quota,
        registrationFee: input.payload.registrationFee,
        description: input.payload.description,
        isActive: input.payload.isActive,
      })
    },
    onSuccess: async (_data, input) => {
      await invalidate()
      toast.success(
        input.id
          ? 'Gelombang berhasil diperbarui.'
          : 'Gelombang berhasil dibuat.',
      )
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyimpan gelombang.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: deleteWave,
    onSuccess: async () => {
      await invalidate()
      toast.success('Gelombang berhasil dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus gelombang.'))
    },
  })

  return {
    wavesQuery,
    saveWave: (id: string | null, payload: WaveFormPayload) =>
      saveMutation.mutateAsync({ id, payload }),
    isSaving: saveMutation.isPending,
    removeWave: (id: string) => deleteMutation.mutateAsync(id),
    isDeleting: deleteMutation.isPending,
  }
}
