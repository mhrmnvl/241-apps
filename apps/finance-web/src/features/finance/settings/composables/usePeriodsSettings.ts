import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import type { PostOpeningBalancePayload } from '../../shared/types'
import { accountsService } from '../services/accountsService'
import { fundsService } from '../services/fundsService'
import { periodsService } from '../services/periodsService'

export function usePeriodsSettings() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const selectedYear = ref(currentYearWib())

  const canReadPeriods = computed(
    () =>
      hasPermission('finance-periods.read') ||
      hasPermission('finance-periods.close') ||
      hasPermission('finance-periods.reopen'),
  )
  const canClosePeriod = computed(() => hasPermission('finance-periods.close'))
  const canReopenPeriod = computed(() =>
    hasPermission('finance-periods.reopen'),
  )
  const canManageOpeningBalance = computed(() =>
    hasPermission('finance-journals.manage'),
  )

  const periodsQuery = useQuery({
    queryKey: ['finance', 'periods', selectedYear],
    queryFn: () => periodsService.listPeriods(selectedYear.value),
    enabled: canReadPeriods,
  })

  const accountsQuery = useQuery({
    queryKey: ['finance', 'accounts', 'opening-balance'],
    queryFn: () =>
      accountsService.listAccounts({ isActive: true, isPosting: true }),
    enabled: canManageOpeningBalance,
  })

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts', 'opening-balance'],
    queryFn: () => accountsService.listCashAccounts(),
    enabled: canManageOpeningBalance,
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds', 'opening-balance'],
    queryFn: () => fundsService.listFunds(),
    enabled: canManageOpeningBalance,
  })

  const closePeriodMutation = useMutation({
    mutationFn: ({ year, month }: { year: number; month: number }) =>
      periodsService.closePeriod(year, month),
    onSuccess: async (closed) => {
      toast.success(`Periode ${closed.month}/${closed.year} berhasil ditutup.`)
      await queryClient.invalidateQueries({
        queryKey: ['finance', 'periods'],
      })
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menutup periode fiskal.'))
    },
  })

  const reopenPeriodMutation = useMutation({
    mutationFn: ({
      year,
      month,
      reopenReason,
    }: {
      year: number
      month: number
      reopenReason: string
    }) => periodsService.reopenPeriod(year, month, { reopenReason }),
    onSuccess: async (reopened) => {
      toast.success(
        `Periode ${reopened.month}/${reopened.year} dibuka kembali.`,
      )
      await queryClient.invalidateQueries({
        queryKey: ['finance', 'periods'],
      })
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal membuka kembali periode fiskal.'),
      )
    },
  })

  const postOpeningBalanceMutation = useMutation({
    mutationFn: (payload: PostOpeningBalancePayload) =>
      periodsService.postOpeningBalance(payload),
    onSuccess: async (entry) => {
      toast.success(`Saldo awal diposting (${entry.entryNumber}).`)
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ['finance', 'dashboard'] }),
        queryClient.invalidateQueries({ queryKey: ['finance', 'accounts'] }),
        queryClient.invalidateQueries({
          queryKey: ['finance', 'cash-accounts'],
        }),
        queryClient.invalidateQueries({ queryKey: ['finance', 'funds'] }),
      ])
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memposting saldo awal.'))
    },
  })

  return {
    selectedYear,
    canReadPeriods,
    canClosePeriod,
    canReopenPeriod,
    canManageOpeningBalance,
    periods: computed(() => periodsQuery.data.value ?? []),
    periodsPending: periodsQuery.isPending,
    periodsError: periodsQuery.isError,
    refetchPeriods: periodsQuery.refetch,
    accounts: computed(() => accountsQuery.data.value ?? []),
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    closePeriodMutation,
    reopenPeriodMutation,
    postOpeningBalanceMutation,
  }
}
