import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import type {
  CreateConcessionPayload,
  CreateFeePackagePayload,
  CreateFeeTypePayload,
  UpdateConcessionPayload,
  UpdateFeePackagePayload,
  UpdateFeeTypePayload,
} from '../../shared/types'
import { feeConfigsService } from '../services/feeConfigsService'

export function useFeeConfigMutations() {
  const queryClient = useQueryClient()

  async function invalidateFeeConfigs() {
    await queryClient.invalidateQueries({
      queryKey: ['finance', 'fee-configs'],
    })
  }

  const createFeeTypeMutation = useMutation({
    mutationFn: (payload: CreateFeeTypePayload) =>
      feeConfigsService.createFeeType(payload),
    onSuccess: async (created) => {
      toast.success(`Jenis biaya "${created.name}" berhasil ditambahkan.`)
      await invalidateFeeConfigs()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan jenis biaya.'))
    },
  })

  const updateFeeTypeMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateFeeTypePayload
    }) => feeConfigsService.updateFeeType(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Jenis biaya "${updated.name}" berhasil diperbarui.`)
      await invalidateFeeConfigs()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui jenis biaya.'))
    },
  })

  const createFeePackageMutation = useMutation({
    mutationFn: (payload: CreateFeePackagePayload) =>
      feeConfigsService.createFeePackage(payload),
    onSuccess: async (created) => {
      toast.success(`Paket biaya "${created.name}" berhasil ditambahkan.`)
      await invalidateFeeConfigs()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan paket biaya.'))
    },
  })

  const updateFeePackageMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateFeePackagePayload
    }) => feeConfigsService.updateFeePackage(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Paket biaya "${updated.name}" berhasil diperbarui.`)
      await invalidateFeeConfigs()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui paket biaya.'))
    },
  })

  const createConcessionMutation = useMutation({
    mutationFn: (payload: CreateConcessionPayload) =>
      feeConfigsService.createConcession(payload),
    onSuccess: async () => {
      toast.success('Keringanan biaya santri berhasil disimpan.')
      await invalidateFeeConfigs()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menyimpan keringanan.'))
    },
  })

  const updateConcessionMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateConcessionPayload
    }) => feeConfigsService.updateConcession(id, payload),
    onSuccess: async () => {
      toast.success('Keringanan biaya santri berhasil diperbarui.')
      await invalidateFeeConfigs()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui keringanan.'))
    },
  })

  return {
    createFeeTypeMutation,
    updateFeeTypeMutation,
    createFeePackageMutation,
    updateFeePackageMutation,
    createConcessionMutation,
    updateConcessionMutation,
  }
}
