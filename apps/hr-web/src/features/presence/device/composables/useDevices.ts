import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { deviceApi } from '../api/deviceApi'
import type { CreateDeviceInput } from '../types'

export const deviceKeys = {
  all: ['presence', 'devices'] as const,
}

export function useDevices() {
  return useQuery({
    queryKey: deviceKeys.all,
    queryFn: () => deviceApi.listAll(),
  })
}

export function useDeviceMutations() {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: deviceKeys.all })

  const registerMutation = useMutation({
    mutationFn: (body: CreateDeviceInput) => deviceApi.register(body),
    onSuccess: invalidate,
  })

  const rotateTokenMutation = useMutation({
    mutationFn: (id: string) => deviceApi.rotateToken(id),
    onSuccess: invalidate,
  })

  return { registerMutation, rotateTokenMutation }
}
