import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { payrollRunApi } from '../api/payrollRunApi'
import type { CreatePayrollRunInput } from '../types'

export const payrollRunKeys = {
  all: ['payroll', 'runs'] as const,
  detail: (id: string) => [...payrollRunKeys.all, id] as const,
  payslips: (id: string) => [...payrollRunKeys.all, id, 'payslips'] as const,
}

export function usePayrollRuns() {
  return useQuery({
    queryKey: payrollRunKeys.all,
    queryFn: () => payrollRunApi.list(),
  })
}

export function usePayrollRunDetail(id: Ref<string>) {
  return useQuery({
    queryKey: computed(() => payrollRunKeys.detail(id.value)),
    queryFn: () => payrollRunApi.get(id.value),
    enabled: computed(() => id.value.length > 0),
  })
}

export function usePayrollRunPayslips(id: Ref<string>) {
  return useQuery({
    queryKey: computed(() => payrollRunKeys.payslips(id.value)),
    queryFn: () => payrollRunApi.listPayslips(id.value),
    enabled: computed(() => id.value.length > 0),
  })
}

export function usePayrollRunMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreatePayrollRunInput) => payrollRunApi.create(body),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: payrollRunKeys.all }),
  })

  const invalidateRun = (id: string) =>
    Promise.all([
      queryClient.invalidateQueries({ queryKey: payrollRunKeys.all }),
      queryClient.invalidateQueries({ queryKey: payrollRunKeys.detail(id) }),
      queryClient.invalidateQueries({ queryKey: payrollRunKeys.payslips(id) }),
    ])

  const recalculateMutation = useMutation({
    mutationFn: (id: string) => payrollRunApi.recalculate(id),
    onSuccess: (_data, id) => invalidateRun(id),
  })

  const submitMutation = useMutation({
    mutationFn: (id: string) => payrollRunApi.submit(id),
    onSuccess: (_data, id) => invalidateRun(id),
  })

  const approveMutation = useMutation({
    mutationFn: (id: string) => payrollRunApi.approve(id),
    onSuccess: (_data, id) => invalidateRun(id),
  })

  return {
    createMutation,
    recalculateMutation,
    submitMutation,
    approveMutation,
  }
}
