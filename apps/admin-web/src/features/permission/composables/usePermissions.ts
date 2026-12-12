import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { extractAdminError } from '@/shared/api/errorMessage'
import { permissionsApi } from '../api/permissionsApi'

export function usePermissions() {
  const queryClient = useQueryClient()

  const permissionsQuery = useQuery({
    queryKey: ['permissions'],
    queryFn: permissionsApi.listPermissions,
  })

  const syncMutation = useMutation({
    mutationFn: permissionsApi.syncPermissions,
    onSuccess: () => {
      toast.success('Katalog permission tersinkron dengan definisi backend.')
      void queryClient.invalidateQueries({ queryKey: ['permissions'] })
    },
    onError: (error: unknown) => {
      toast.error(extractAdminError(error, 'Gagal menyinkronkan permission.'))
    },
  })

  return {
    permissionsQuery,
    syncMutation,
  }
}
