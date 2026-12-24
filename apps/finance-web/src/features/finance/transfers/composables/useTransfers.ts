import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  CreateCashTransferPayload,
  CreateFundTransferPayload,
} from '../../shared/types'
import { transfersService } from '../services/transfersService'
import {
  useTransferTabQuery,
  type TransferSortState,
} from './useTransferTabQuery'
import { queryKeys } from '@/shared/queryKeys'

export type { TransferSortState }

export function useTransfers() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadCashTransfers = computed(() => can('finance-transactions.read'))
  const canCreateCashTransfer = computed(() =>
    can('finance-transactions.approve'),
  )
  const canVoidCashTransfer = computed(() => can('finance-transactions.void'))
  const canReadFundTransfers = computed(() =>
    can('finance-fund-transfers.read'),
  )
  const canManageFundTransfer = computed(() =>
    can('finance-fund-transfers.manage'),
  )

  const cashTab = useTransferTabQuery()
  const fundTab = useTransferTabQuery()

  const cashTransfersQuery = useQuery({
    queryKey: queryKeys.cashTransfers(cashTab.queryParams),
    queryFn: () =>
      transfersService.listCashTransfers(cashTab.queryParams.value),
    enabled: canReadCashTransfers,
  })
  const fundTransfersQuery = useQuery({
    queryKey: queryKeys.fundTransfers(fundTab.queryParams),
    queryFn: () =>
      transfersService.listFundTransfers(fundTab.queryParams.value),
    enabled: canReadFundTransfers,
  })
  const cashAccountsQuery = useQuery({
    queryKey: queryKeys.cashAccounts,
    queryFn: () => accountsService.listCashAccounts(),
  })
  const fundsQuery = useQuery({
    queryKey: queryKeys.funds,
    queryFn: () => fundsService.listFunds(),
  })

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [
      ['finance', 'transfers'],
      ['finance', 'cash-transfers'],
      ['finance', 'fund-transfers'],
    ])
  }

  const createCashTransferMutation = useMutation({
    mutationFn: (payload: CreateCashTransferPayload) =>
      transfersService.createCashTransfer(payload),
    onSuccess: async (created) => {
      toast.success(`Pindah kas ${created.documentNumber} diposting.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menyimpan pindah kas.'))
    },
  })

  const voidCashTransferMutation = useMutation({
    mutationFn: ({
      id,
      voidReason,
      reversalDate,
    }: {
      id: string
      voidReason: string
      reversalDate?: string
    }) => transfersService.voidCashTransfer(id, { voidReason, reversalDate }),
    onSuccess: async (voided) => {
      toast.success(`Pindah kas ${voided.documentNumber} dibatalkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal membatalkan pindah kas.'))
    },
  })

  const createFundTransferMutation = useMutation({
    mutationFn: (payload: CreateFundTransferPayload) =>
      transfersService.createFundTransfer(payload),
    onSuccess: async (created) => {
      toast.success(`Pindah pos ${created.documentNumber} diposting.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menyimpan pindah pos.'))
    },
  })

  const voidFundTransferMutation = useMutation({
    mutationFn: ({
      id,
      voidReason,
      reversalDate,
    }: {
      id: string
      voidReason: string
      reversalDate?: string
    }) => transfersService.voidFundTransfer(id, { voidReason, reversalDate }),
    onSuccess: async (voided) => {
      toast.success(`Pindah pos ${voided.documentNumber} dibatalkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal membatalkan pindah pos.'))
    },
  })

  return {
    canReadCashTransfers,
    canCreateCashTransfer,
    canVoidCashTransfer,
    canReadFundTransfers,
    canManageFundTransfer,
    cashPage: cashTab.page,
    cashPageSize: cashTab.pageSize,
    cashSort: cashTab.sort,
    cashStatus: cashTab.status,
    cashCashFilter: cashTab.cashAccountId,
    cashFundFilter: cashTab.fundId,
    cashDateRange: cashTab.dateRange,
    cashTransfers: computed(() => cashTransfersQuery.data.value?.data ?? []),
    cashTotalItems: computed(
      () => cashTransfersQuery.data.value?.meta.total ?? 0,
    ),
    cashPending: cashTransfersQuery.isPending,
    cashError: cashTransfersQuery.isError,
    refetchCash: cashTransfersQuery.refetch,
    fundPage: fundTab.page,
    fundPageSize: fundTab.pageSize,
    fundSort: fundTab.sort,
    fundStatus: fundTab.status,
    fundCashFilter: fundTab.cashAccountId,
    fundFundFilter: fundTab.fundId,
    fundDateRange: fundTab.dateRange,
    fundTransfers: computed(() => fundTransfersQuery.data.value?.data ?? []),
    fundTotalItems: computed(
      () => fundTransfersQuery.data.value?.meta.total ?? 0,
    ),
    fundPending: fundTransfersQuery.isPending,
    fundError: fundTransfersQuery.isError,
    refetchFund: fundTransfersQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    createCashTransferMutation,
    voidCashTransferMutation,
    createFundTransferMutation,
    voidFundTransferMutation,
  }
}
