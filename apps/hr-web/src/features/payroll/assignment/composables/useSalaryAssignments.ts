import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { salaryAssignmentApi } from '../api/salaryAssignmentApi'
import type { CreateSalaryAssignmentInput } from '../types'

export const salaryAssignmentKeys = {
  all: ['payroll', 'assignments'] as const,
  byUser: (userId: string) => [...salaryAssignmentKeys.all, userId] as const,
}

export function useSalaryAssignments(userId: Ref<string>) {
  return useQuery({
    queryKey: computed(() => salaryAssignmentKeys.byUser(userId.value)),
    queryFn: () => salaryAssignmentApi.listByUser(userId.value),
    enabled: computed(() => userId.value.length > 0),
  })
}

export function useSalaryAssignmentMutations(userId: Ref<string>) {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({
      queryKey: salaryAssignmentKeys.byUser(userId.value),
    })

  const createMutation = useMutation({
    mutationFn: (body: CreateSalaryAssignmentInput) =>
      salaryAssignmentApi.create(body),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => salaryAssignmentApi.remove(id),
    onSuccess: invalidate,
  })

  return { createMutation, deleteMutation }
}
