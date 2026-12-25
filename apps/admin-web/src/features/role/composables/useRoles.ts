import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { rolesApi } from '../api/rolesApi'
import type { CreateRolePayload, RoleUsage, UpdateRolePayload } from '../types'
import { queryKeys } from '@/shared/queryKeys'

async function safeRoleUsage(): Promise<RoleUsage[]> {
  try {
    return await rolesApi.getRoleUsage()
  } catch {
    return []
  }
}

export function useRoles(options: { loadList?: boolean } = {}) {
  const queryClient = useQueryClient()

  const rolesQuery = useQuery({
    queryKey: queryKeys.roles,
    queryFn: rolesApi.listRoles,
    enabled: options.loadList ?? true,
  })

  const usageQuery = useQuery({
    queryKey: queryKeys.rolesInventoryUsage,
    queryFn: safeRoleUsage,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => rolesApi.deleteRole(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.roles })
      toast.success('Berhasil menghapus role')
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus role.'))
    },
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateRolePayload) => rolesApi.createRole(payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.roles })
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateRolePayload }) =>
      rolesApi.updateRole(id, data),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.roles })
    },
  })

  return {
    rolesQuery,
    usageQuery,
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
