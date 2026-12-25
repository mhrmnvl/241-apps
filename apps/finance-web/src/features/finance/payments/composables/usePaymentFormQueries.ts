import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { computed, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { billsService } from '../../bills/services/billsService'
import { feeConfigsService } from '../../fee-configs/services/feeConfigsService'
import { accountsService } from '../../settings/services/accountsService'
import { referencesService } from '../../shared/services/referencesService'
import type {
  BillLineItem,
  FeeTypeItem,
  StudentBillItem,
  StudentPaymentItem,
} from '../../shared/types'
import { paymentsService } from '../services/paymentsService'
import { groupPayableBillsByActivity } from '../utils/activityGroup'
import { queryKeys } from '@/shared/queryKeys'

export function usePaymentFormQueries(selectedPayerUserId: Ref<string>) {
  const { can } = useRoleGuard()

  const canReadBills = computed(() => can('finance-bills.read'))
  const canCreateBills = computed(() => can('finance-bills.create'))
  const canReadFeeConfigs = computed(() => can('finance-fee-configs.read'))
  const canReadPayments = computed(() => can('finance-payments.read'))
  const canReadReferences = computed(() => can('finance-reports.read'))
  const canQuickIssueBill = computed(
    () =>
      canCreateBills.value &&
      canReadReferences.value &&
      canReadFeeConfigs.value,
  )

  const cashAccountsQuery = useQuery({
    queryKey: queryKeys.cashAccounts,
    queryFn: () => accountsService.listCashAccounts(),
  })
  const feeTypesQuery = useQuery({
    queryKey: queryKeys.feeConfigsTypes,
    queryFn: () => feeConfigsService.listFeeTypes(),
    enabled: canReadFeeConfigs,
  })
  const feePackagesQuery = useQuery({
    queryKey: queryKeys.feeConfigsPackages,
    queryFn: () => feeConfigsService.listFeePackages(),
    enabled: computed(() => canReadFeeConfigs.value && canCreateBills.value),
  })
  const academicYearsQuery = useQuery({
    queryKey: queryKeys.referencesAcademicYears,
    queryFn: () => referencesService.listAcademicYears(),
    enabled: computed(() => canReadReferences.value && canCreateBills.value),
  })
  const semestersQuery = useQuery({
    queryKey: queryKeys.referencesSemesters,
    queryFn: () => referencesService.listSemesters(),
    enabled: computed(() => canReadReferences.value && canCreateBills.value),
  })
  const studentsQuery = useQuery({
    queryKey: queryKeys.referencesStudentsAll,
    queryFn: () => referencesService.searchStudents(),
    enabled: canReadReferences,
  })
  const applicantsQuery = useQuery({
    queryKey: queryKeys.referencesApplicantsAll,
    queryFn: () => referencesService.searchApplicants(),
    enabled: canReadReferences,
  })
  const billsQuery = useQuery({
    queryKey: queryKeys.billsPayable(selectedPayerUserId),
    queryFn: () =>
      fetchAllPages((page, limit) =>
        billsService.list({
          payerUserId: selectedPayerUserId.value,
          page,
          limit,
        }),
      ),
    enabled: computed(
      () => canReadBills.value && Boolean(selectedPayerUserId.value),
    ),
  })
  const payerPaymentsQuery = useQuery({
    queryKey: queryKeys.paymentsByPayer(selectedPayerUserId),
    queryFn: () =>
      paymentsService.list({
        payerUserId: selectedPayerUserId.value,
        limit: 10,
        sortBy: 'paymentDate',
        sortOrder: 'desc',
      }),
    enabled: computed(
      () => canReadPayments.value && Boolean(selectedPayerUserId.value),
    ),
  })

  const cashAccounts = computed(() => cashAccountsQuery.data.value ?? [])
  const feeTypes = computed(() => feeTypesQuery.data.value ?? [])
  const feeTypesById = computed(
    () => new Map<string, FeeTypeItem>(feeTypes.value.map((ft) => [ft.id, ft])),
  )
  const defaultCashAccountId = computed(
    () =>
      cashAccounts.value.find((item) => item.isActive && item.isDefault)?.id ??
      findActive(cashAccounts.value)?.id ??
      '',
  )
  const cashAccountOptions = computed(() =>
    cashAccounts.value
      .filter((item) => item.isActive)
      .map((item) => ({
        value: item.id,
        label: `${item.code} - ${item.name}`,
      })),
  )
  const payableBills = computed<StudentBillItem[]>(() =>
    (billsQuery.data.value ?? []).filter(
      (bill) =>
        (bill.status === 'OPEN' || bill.status === 'PARTIAL') &&
        bill.remainingAmount > 0 &&
        bill.items.some((item) => !item.isVoided && item.remainingAmount > 0),
    ),
  )
  const payerPayments = computed<StudentPaymentItem[]>(
    () => payerPaymentsQuery.data.value?.data ?? [],
  )
  const payableItemsById = computed(() => {
    const map = new Map<string, BillLineItem>()
    for (const bill of payableBills.value) {
      for (const item of bill.items) {
        if (!item.isVoided && item.remainingAmount > 0) {
          map.set(item.id, item)
        }
      }
    }
    return map
  })
  const payableActivityGroups = computed(() =>
    groupPayableBillsByActivity(payableBills.value, feeTypesById.value),
  )

  return {
    canReadBills,
    canReadPayments,
    canQuickIssueBill,
    feeTypes,
    feePackages: computed(() => feePackagesQuery.data.value ?? []),
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    semesters: computed(() => semestersQuery.data.value ?? []),
    students: computed(() => studentsQuery.data.value ?? []),
    applicants: computed(() => applicantsQuery.data.value ?? []),
    defaultCashAccountId,
    cashAccountOptions,
    billsQuery,
    payerPaymentsQuery,
    payableBills,
    payerPayments,
    payableItemsById,
    payableActivityGroups,
  }
}
