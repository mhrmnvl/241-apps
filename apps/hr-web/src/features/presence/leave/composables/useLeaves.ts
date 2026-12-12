import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { isHttpStatus } from '@/shared/api/errorMessage'
import { leaveApi } from '../api/leaveApi'
import type { CreateLeaveRequestInput } from '../types'

export const leaveKeys = {
  all: ['presence', 'leaves'] as const,
  mine: ['presence', 'leaves', 'me'] as const,
  balances: ['presence', 'leaves', 'balances'] as const,
  requests: ['presence', 'leaves', 'requests'] as const,
}

export function useMyLeaves() {
  return useQuery({
    queryKey: leaveKeys.mine,
    queryFn: () => leaveApi.listMine(),
  })
}

export function useMyLeaveBalances() {
  return useQuery({
    queryKey: leaveKeys.balances,
    queryFn: () => leaveApi.listMyBalances(),
  })
}

export function useLeaveRequests() {
  return useQuery({
    queryKey: leaveKeys.requests,
    queryFn: () => leaveApi.listRequests(),
    retry: (count, error) => !isHttpStatus(error, 403) && count < 1,
  })
}

export function useLeaveMutations() {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: leaveKeys.all })

  const submitMutation = useMutation({
    mutationFn: (body: CreateLeaveRequestInput) => leaveApi.submit(body),
    onSuccess: invalidate,
  })

  const withdrawMutation = useMutation({
    mutationFn: (id: string) => leaveApi.withdraw(id),
    onSuccess: invalidate,
  })

  const approveMutation = useMutation({
    mutationFn: (id: string) => leaveApi.approve(id),
    onSuccess: invalidate,
  })

  const rejectMutation = useMutation({
    mutationFn: (payload: { id: string; reason: string }) =>
      leaveApi.reject(payload.id, payload.reason),
    onSuccess: invalidate,
  })

  return {
    submitMutation,
    withdrawMutation,
    approveMutation,
    rejectMutation,
  }
}
