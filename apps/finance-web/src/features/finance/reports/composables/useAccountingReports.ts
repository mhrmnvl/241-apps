import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import type {
  ActivityQuery,
  BalanceSheetQuery,
  CashFlowQuery,
  DateRangeValue,
  ExportReportQuery,
  GeneralLedgerQuery,
  TrialBalanceQuery,
} from '../../shared/types'
import {
  defaultMonthDateRange,
  reportsService,
} from '../services/reportsService'
import { useSemesterPresets } from './useSemesterPresets'

export type AccountingReportTab =
  | 'general-ledger'
  | 'trial-balance'
  | 'activity'
  | 'balance-sheet'
  | 'cash-flow'

export function useAccountingReports() {
  const { hasPermission } = useAuthSession()
  const canExport = computed(() => hasPermission('finance-reports.export'))
  const { semesterPresets } = useSemesterPresets()

  const activeTab = ref<AccountingReportTab>('general-ledger')
  const dateRange = ref<DateRangeValue>(defaultMonthDateRange())
  const asOfDate = ref<string>(todayWib())
  const glAccountFilter = ref<string>('')
  const fundFilter = ref<string>('ALL')

  const accountsQuery = useQuery({
    queryKey: ['finance', 'accounts'],
    queryFn: () => accountsService.listAccounts(),
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  const generalLedgerParams = computed<GeneralLedgerQuery>(() => ({
    ...(dateRange.value.start && { fromDate: dateRange.value.start }),
    ...(dateRange.value.end && { toDate: dateRange.value.end }),
    ...(glAccountFilter.value && { accountId: glAccountFilter.value }),
    ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
  }))

  const trialBalanceParams = computed<TrialBalanceQuery>(() => ({
    ...(dateRange.value.start && { fromDate: dateRange.value.start }),
    ...(dateRange.value.end && { toDate: dateRange.value.end }),
    ...(dateRange.value.end && { asOfDate: dateRange.value.end }),
    ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
  }))

  const activityParams = computed<ActivityQuery>(() => ({
    ...(dateRange.value.start && { fromDate: dateRange.value.start }),
    ...(dateRange.value.end && { toDate: dateRange.value.end }),
  }))

  const balanceSheetParams = computed<BalanceSheetQuery>(() => ({
    ...(asOfDate.value && { asOfDate: asOfDate.value }),
  }))

  const cashFlowParams = computed<CashFlowQuery>(() => ({
    ...(dateRange.value.start && { fromDate: dateRange.value.start }),
    ...(dateRange.value.end && { toDate: dateRange.value.end }),
    ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
  }))

  const generalLedgerQuery = useQuery({
    queryKey: ['finance', 'reports', 'general-ledger', generalLedgerParams],
    queryFn: () => reportsService.getGeneralLedger(generalLedgerParams.value),
    enabled: computed(() => activeTab.value === 'general-ledger'),
  })

  const trialBalanceQuery = useQuery({
    queryKey: ['finance', 'reports', 'trial-balance', trialBalanceParams],
    queryFn: () => reportsService.getTrialBalance(trialBalanceParams.value),
    enabled: computed(() => activeTab.value === 'trial-balance'),
  })

  const activityQuery = useQuery({
    queryKey: ['finance', 'reports', 'activity', activityParams],
    queryFn: () => reportsService.getActivity(activityParams.value),
    enabled: computed(() => activeTab.value === 'activity'),
  })

  const balanceSheetQuery = useQuery({
    queryKey: ['finance', 'reports', 'balance-sheet', balanceSheetParams],
    queryFn: () => reportsService.getBalanceSheet(balanceSheetParams.value),
    enabled: computed(() => activeTab.value === 'balance-sheet'),
  })

  const cashFlowQuery = useQuery({
    queryKey: ['finance', 'reports', 'cash-flow', cashFlowParams],
    queryFn: () => reportsService.getCashFlow(cashFlowParams.value),
    enabled: computed(() => activeTab.value === 'cash-flow'),
  })

  function activeExportQuery(): ExportReportQuery {
    switch (activeTab.value) {
      case 'general-ledger':
        return generalLedgerParams.value
      case 'trial-balance':
        return trialBalanceParams.value
      case 'activity':
        return activityParams.value
      case 'balance-sheet':
        return balanceSheetParams.value
      case 'cash-flow':
        return cashFlowParams.value
    }
  }

  const exportMutation = useMutation({
    mutationFn: () =>
      reportsService.exportExcel(activeTab.value, activeExportQuery()),
    onSuccess: () => {
      toast.success('Berkas Excel laporan akuntansi berhasil diunduh.')
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mengekspor laporan akuntansi.'),
      )
    },
  })

  const isActivePending = computed(() => {
    switch (activeTab.value) {
      case 'general-ledger':
        return generalLedgerQuery.isPending.value
      case 'trial-balance':
        return trialBalanceQuery.isPending.value
      case 'activity':
        return activityQuery.isPending.value
      case 'balance-sheet':
        return balanceSheetQuery.isPending.value
      case 'cash-flow':
        return cashFlowQuery.isPending.value
    }
  })

  const isActiveError = computed(() => {
    switch (activeTab.value) {
      case 'general-ledger':
        return generalLedgerQuery.isError.value
      case 'trial-balance':
        return trialBalanceQuery.isError.value
      case 'activity':
        return activityQuery.isError.value
      case 'balance-sheet':
        return balanceSheetQuery.isError.value
      case 'cash-flow':
        return cashFlowQuery.isError.value
    }
  })

  return {
    canExport,
    activeTab,
    dateRange,
    asOfDate,
    glAccountFilter,
    fundFilter,
    accounts: computed(() => accountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    semesterPresets,
    generalLedgerQuery,
    trialBalanceQuery,
    activityQuery,
    balanceSheetQuery,
    cashFlowQuery,
    isActivePending,
    isActiveError,
    exportMutation,
  }
}
