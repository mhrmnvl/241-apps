import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { computed, ref, type InjectionKey } from 'vue'
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { computeTotalPages } from '@/features/finance/shared/pagination'
import type { TransferConfirmationItem } from '@/features/finance/shared/types'
import type { CreateMeTransferConfirmationPayload } from '../api/myFinanceApi'
import { myFinanceService } from '../services/myFinanceService'
import {
  useMyFinanceFilters,
  type MyFinanceTab,
  type MySortState,
} from './useMyFinanceFilters'

export type { MyFinanceTab, MySortState }

export function useMyFinance() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canReadBills = computed(() => hasPermission('finance-bills.read-own'))
  const canReadSavings = computed(() =>
    hasPermission('finance-savings.read-own'),
  )

  const activeTab = ref<MyFinanceTab>(
    !canReadBills.value && canReadSavings.value ? 'savings' : 'bills',
  )
  const transferDialogOpen = ref(false)

  const filters = useMyFinanceFilters()

  const summaryQuery = useQuery({
    queryKey: ['finance', 'my-finance', 'summary'],
    queryFn: () => myFinanceService.getSummary(),
    enabled: canReadBills,
  })

  const billsQuery = useQuery({
    queryKey: ['finance', 'my-finance', 'bills', filters.billsQueryParams],
    queryFn: () => myFinanceService.listBills(filters.billsQueryParams.value),
    enabled: canReadBills,
    placeholderData: keepPreviousData,
  })

  const paymentsQuery = useQuery({
    queryKey: [
      'finance',
      'my-finance',
      'payments',
      filters.paymentsQueryParams,
    ],
    queryFn: () =>
      myFinanceService.listPayments(filters.paymentsQueryParams.value),
    enabled: canReadBills,
    placeholderData: keepPreviousData,
  })

  const savingsQuery = useQuery({
    queryKey: ['finance', 'my-finance', 'savings', filters.savingsQueryParams],
    queryFn: () =>
      myFinanceService.getSavings(filters.savingsQueryParams.value),
    enabled: canReadSavings,
    placeholderData: keepPreviousData,
  })

  const transferableBillsQuery = useQuery({
    queryKey: ['finance', 'my-finance', 'transferable-bills'],
    queryFn: () =>
      fetchAllPages((page, limit) =>
        myFinanceService.listBills({ page, limit }),
      ),
    enabled: computed(() => canReadBills.value && transferDialogOpen.value),
  })

  const bankAccountsQuery = useQuery({
    queryKey: ['finance', 'my-finance', 'bank-accounts'],
    queryFn: () => myFinanceService.listBankAccounts(),
    enabled: canReadBills,
  })

  const transferConfirmationsQuery = useQuery({
    queryKey: [
      'finance',
      'my-finance',
      'transfer-confirmations',
      filters.transferQueryParams,
    ],
    queryFn: () =>
      myFinanceService.listTransferConfirmations(
        filters.transferQueryParams.value,
      ),
    enabled: canReadBills,
    placeholderData: keepPreviousData,
  })

  const createTransferConfirmationMutation = useMutation({
    mutationFn: (payload: CreateMeTransferConfirmationPayload) =>
      myFinanceService.createTransferConfirmation(payload),
    onSuccess: (created) => {
      toast.success(
        `Konfirmasi transfer ${created.confirmationNumber} berhasil dikirim.`,
      )
      void queryClient.invalidateQueries({
        queryKey: ['finance', 'my-finance', 'transfer-confirmations'],
      })
    },
  })

  async function downloadTransferProof(item: TransferConfirmationItem) {
    try {
      const blob = await myFinanceService.downloadTransferConfirmationProof(
        item.id,
      )
      downloadBlob(blob, item.proofFile.originalName)
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal mengunduh berkas bukti transfer.'),
      )
    }
  }

  const savingsBalance = computed<number | null>(() => {
    if (savingsQuery.data.value?.meta) {
      return savingsQuery.data.value.meta.currentBalance
    }
    if (savingsQuery.isError.value) {
      return null
    }
    return summaryQuery.data.value?.savingsBalance ?? null
  })

  const transferConfirmationsTotalPages = computed(() => {
    const meta = transferConfirmationsQuery.data.value?.meta
    if (!meta) return 1
    return computeTotalPages(meta.total, meta.limit)
  })

  return {
    canReadBills,
    canReadSavings,
    activeTab,
    summary: summaryQuery.data,
    summaryPending: summaryQuery.isPending,
    summaryError: summaryQuery.isError,
    refetchSummary: summaryQuery.refetch,
    ...filters,
    bills: computed(() => billsQuery.data.value?.data ?? []),
    billsTotalItems: computed(() => billsQuery.data.value?.meta.total ?? 0),
    billsLoading: billsQuery.isFetching,
    billsError: billsQuery.isError,
    refetchBills: billsQuery.refetch,
    payments: computed(() => paymentsQuery.data.value?.data ?? []),
    paymentsTotalItems: computed(
      () => paymentsQuery.data.value?.meta.total ?? 0,
    ),
    paymentsLoading: paymentsQuery.isFetching,
    paymentsError: paymentsQuery.isError,
    refetchPayments: paymentsQuery.refetch,
    savingsTransactions: computed(() => savingsQuery.data.value?.data ?? []),
    savingsMeta: computed(() => savingsQuery.data.value?.meta ?? null),
    savingsTotalItems: computed(() => savingsQuery.data.value?.meta.total ?? 0),
    savingsBalance,
    savingsPending: savingsQuery.isPending,
    savingsLoading: savingsQuery.isFetching,
    savingsError: savingsQuery.isError,
    refetchSavings: savingsQuery.refetch,
    bankAccounts: computed(() => bankAccountsQuery.data.value ?? []),
    bankAccountsLoading: bankAccountsQuery.isFetching,
    transferDialogOpen,
    transferableBills: computed(
      () =>
        transferableBillsQuery.data.value ?? billsQuery.data.value?.data ?? [],
    ),
    transferConfirmations: computed(
      () => transferConfirmationsQuery.data.value?.data ?? [],
    ),
    transferConfirmationsTotal: computed(
      () => transferConfirmationsQuery.data.value?.meta.total ?? 0,
    ),
    transferConfirmationsTotalPages,
    transferConfirmationsLoading: transferConfirmationsQuery.isFetching,
    transferConfirmationsError: transferConfirmationsQuery.isError,
    refetchTransferConfirmations: transferConfirmationsQuery.refetch,
    createTransferConfirmationMutation,
    downloadTransferProof,
  }
}

export type MyFinanceState = ReturnType<typeof useMyFinance>

export const MY_FINANCE_KEY: InjectionKey<MyFinanceState> = Symbol('my-finance')
