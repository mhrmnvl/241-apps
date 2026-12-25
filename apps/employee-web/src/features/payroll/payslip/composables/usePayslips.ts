import { computed, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { isHttpStatus } from '@/shared/api/errorMessage'
import { payslipApi } from '../api/payslipApi'

export const payslipKeys = {
  all: ['payroll', 'payslips'] as const,
  mine: (period: { year?: number; month?: number } | null) =>
    [
      ...payslipKeys.all,
      'me',
      period?.year ?? 'latest',
      period?.month ?? 'latest',
    ] as const,
  detail: (id: string) => [...payslipKeys.all, id] as const,
}

export function useMyPayslip(
  period: Ref<{ year: number; month: number } | null>,
) {
  return useQuery({
    queryKey: computed(() => payslipKeys.mine(period.value)),
    queryFn: () => payslipApi.mine(period.value ?? undefined),
    retry: (failureCount, error) =>
      !isHttpStatus(error, 404) && failureCount < 1,
  })
}

export function usePayslipDetail(id: Ref<string>) {
  return useQuery({
    queryKey: computed(() => payslipKeys.detail(id.value)),
    queryFn: () => payslipApi.getById(id.value),
    enabled: computed(() => id.value.length > 0),
  })
}
