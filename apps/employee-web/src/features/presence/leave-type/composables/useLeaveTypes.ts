import { toValue, type MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { isHttpStatus } from '@/shared/api/errorMessage'
import { leaveTypeApi } from '../api/leaveTypeApi'
import type { CreateLeaveTypeInput, UpdateLeaveTypeInput } from '../types'

export const leaveTypeKeys = {
  all: ['presence', 'leave-types'] as const,
  list: (includeInactive: boolean) =>
    [...leaveTypeKeys.all, includeInactive] as const,
}

export function useLeaveTypes(
  includeInactive = true,
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: leaveTypeKeys.list(includeInactive),
    queryFn: () => leaveTypeApi.list(includeInactive),
    enabled: () => toValue(enabled),
    retry: (count, error) => !isHttpStatus(error, 403) && count < 1,
  })
}

export function useLeaveTypeMutations() {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: leaveTypeKeys.all })

  const createMutation = useMutation({
    mutationFn: (body: CreateLeaveTypeInput) => leaveTypeApi.create(body),
    onSuccess: invalidate,
  })

  const updateMutation = useMutation({
    mutationFn: (payload: { id: string; body: UpdateLeaveTypeInput }) =>
      leaveTypeApi.update(payload.id, payload.body),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => leaveTypeApi.remove(id),
    onSuccess: invalidate,
  })

  return { createMutation, updateMutation, deleteMutation }
}
