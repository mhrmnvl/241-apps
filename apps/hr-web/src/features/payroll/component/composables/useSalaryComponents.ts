import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { salaryComponentApi } from '../api/salaryComponentApi'
import type {
  CreateSalaryComponentInput,
  UpdateSalaryComponentInput,
} from '../types'

export const salaryComponentKeys = {
  all: ['payroll', 'components'] as const,
}

export function useSalaryComponents() {
  return useQuery({
    queryKey: salaryComponentKeys.all,
    queryFn: () => salaryComponentApi.list(true),
  })
}

export function useSalaryComponentMutations() {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: salaryComponentKeys.all })

  const createMutation = useMutation({
    mutationFn: (body: CreateSalaryComponentInput) =>
      salaryComponentApi.create(body),
    onSuccess: invalidate,
  })

  const updateMutation = useMutation({
    mutationFn: (payload: { id: string; body: UpdateSalaryComponentInput }) =>
      salaryComponentApi.update(payload.id, payload.body),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => salaryComponentApi.remove(id),
    onSuccess: invalidate,
  })

  return { createMutation, updateMutation, deleteMutation }
}
