import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { addressApi } from '@mts241alikhlash/platform/address'
import { lookupKeys } from '@/features/lookup/composables/useLookups'
import { employeeApi } from '../api/employeeApi'
import type {
  CreateEmployeeWithRelationsInput,
  CreateEmployeeWithRelationsResult,
  UpdateEmployeeInput,
} from '../types'
import { employeeKeys } from './useEmployees'

export function useEmployeeMutations() {
  const queryClient = useQueryClient()

  function invalidateEmployees() {
    void queryClient.invalidateQueries({ queryKey: employeeKeys.all })
    void queryClient.invalidateQueries({ queryKey: lookupKeys.employees })
  }

  const updateMutation = useMutation({
    mutationFn: (input: { id: string; data: UpdateEmployeeInput }) =>
      employeeApi.update(input.id, input.data),
    onSuccess: invalidateEmployees,
  })

  const replacePrimaryPositionMutation = useMutation({
    mutationFn: (input: {
      employeeId: string
      positionId: string
      oldPositionLinkId: string | null
    }) =>
      employeeApi.createPosition(input.employeeId, {
        positionId: input.positionId,
        hireDate: todayWib(),
        isPrimary: true,
        replacesId: input.oldPositionLinkId,
      }),
    onSuccess: invalidateEmployees,
  })

  const addPositionMutation = useMutation({
    mutationFn: (input: { employeeId: string; positionId: string }) =>
      employeeApi.createPosition(input.employeeId, {
        positionId: input.positionId,
        hireDate: todayWib(),
        isPrimary: false,
      }),
    onSuccess: invalidateEmployees,
  })

  const removePositionMutation = useMutation({
    mutationFn: (input: { employeeId: string; id: string }) =>
      employeeApi.removePosition(input.employeeId, input.id),
    onSuccess: invalidateEmployees,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => employeeApi.remove(id),
    onSuccess: invalidateEmployees,
  })

  const toggleActiveMutation = useMutation({
    mutationFn: (input: { id: string; isActive: boolean }) =>
      employeeApi.toggleActive(input.id, input.isActive),
    onSuccess: invalidateEmployees,
  })

  const createWithRelationsMutation = useMutation({
    mutationFn: async (
      input: CreateEmployeeWithRelationsInput,
    ): Promise<CreateEmployeeWithRelationsResult> => {
      const warnings: string[] = []
      const employee = await employeeApi.create(input.core)
      const userId = employee.user?.id ?? employee.userId

      if (input.address && userId) {
        try {
          await addressApi.createAddressForUser(userId, input.address)
        } catch (error: unknown) {
          warnings.push(readServiceError(error, 'Alamat gagal disimpan.'))
        }
      }

      for (const pos of input.positions ?? []) {
        try {
          await employeeApi.createPosition(employee.id, {
            positionId: pos.positionId,
            hireDate: pos.hireDate,
            isPrimary: pos.isPrimary,
          })
        } catch (error: unknown) {
          warnings.push(
            readServiceError(error, 'Sebagian jabatan gagal disimpan.'),
          )
        }
      }

      return {
        success: true,
        employeeId: employee.id,
        userId,
        warnings,
      }
    },
    onSuccess: invalidateEmployees,
  })

  return {
    invalidateEmployees,
    updateMutation,
    replacePrimaryPositionMutation,
    addPositionMutation,
    removePositionMutation,
    deleteMutation,
    toggleActiveMutation,
    createWithRelationsMutation,
  }
}
