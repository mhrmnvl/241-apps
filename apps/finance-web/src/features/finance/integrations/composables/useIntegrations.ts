import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  PostAdmissionPaymentsPayload,
  PostPayrollRunPayload,
} from '../../shared/types'
import { integrationsService } from '../services/integrationsService'

export const ADMISSION_QUEUE_LIMIT = 500

export function useIntegrations() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canPost = computed(() => hasPermission('finance-integrations.post'))
  const canAccess = canPost

  const payrollYearFilter = ref<string>('ALL')

  const admissionQuery = useQuery({
    queryKey: computed(() => ['finance', 'integrations', 'admission']),
    queryFn: () =>
      integrationsService.listAdmissionPayments({
        limit: ADMISSION_QUEUE_LIMIT,
      }),
    enabled: canAccess,
  })

  const admissionQueueTruncated = computed(
    () => (admissionQuery.data.value?.length ?? 0) >= ADMISSION_QUEUE_LIMIT,
  )

  const payrollQuery = useQuery({
    queryKey: computed(() => [
      'finance',
      'integrations',
      'payroll',
      payrollYearFilter.value,
    ]),
    queryFn: () =>
      integrationsService.listPayrollRuns(
        payrollYearFilter.value === 'ALL'
          ? undefined
          : { year: Number(payrollYearFilter.value) },
      ),
    enabled: canAccess,
  })

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
    enabled: canAccess,
  })

  const accountsQuery = useQuery({
    queryKey: ['finance', 'accounts'],
    queryFn: () => accountsService.listAccounts(),
    enabled: canAccess,
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
    enabled: canAccess,
  })

  const postAdmissionMutation = useMutation({
    mutationFn: (payload: PostAdmissionPaymentsPayload) =>
      integrationsService.postAdmissionPayments(payload),
    onSuccess: async (result) => {
      toast.success(
        `${result.importedCount} pembayaran PPDB berhasil diposting ke jurnal.`,
      )
      await invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'integrations'],
      ])
    },
    onError: (error) => {
      toast.error(
        readServiceError(error, 'Gagal memposting pembayaran PPDB.'),
      )
    },
  })

  const postPayrollMutation = useMutation({
    mutationFn: (payload: PostPayrollRunPayload) =>
      integrationsService.postPayrollRun(payload),
    onSuccess: async (result) => {
      toast.success(
        `Daftar gaji berhasil diposting (${result.journal.entryNumber}).`,
      )
      await invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'integrations'],
      ])
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal memposting daftar gaji.'))
    },
  })

  return {
    canPost,
    canAccess,
    payrollYearFilter,
    admissionPayments: computed(() => admissionQuery.data.value ?? []),
    admissionQueueTruncated,
    admissionPending: admissionQuery.isPending,
    admissionError: admissionQuery.isError,
    refetchAdmissions: admissionQuery.refetch,
    payrollRuns: computed(() => payrollQuery.data.value ?? []),
    payrollPending: payrollQuery.isPending,
    payrollError: payrollQuery.isError,
    refetchPayrolls: payrollQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    accounts: computed(() => accountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    postAdmissionMutation,
    postPayrollMutation,
  }
}
