import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { computed, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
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

export function usePaymentFormQueries(selectedPayerUserId: Ref<string>) {
  const { hasPermission } = useAuthSession()

  const canReadBills = computed(() => hasPermission('finance-bills.read'))
  const canCreateBills = computed(() => hasPermission('finance-bills.create'))
  const canReadFeeConfigs = computed(() =>
    hasPermission('finance-fee-configs.read'),
  )
  const canReadPayments = computed(() => hasPermission('finance-payments.read'))
  const canReadReferences = computed(() =>
    hasPermission('finance-reports.read'),
  )
  const canQuickIssueBill = computed(
    () =>
      canCreateBills.value &&
      canReadReferences.value &&
      canReadFeeConfigs.value,
  )

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
  })
  const feeTypesQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'types'],
    queryFn: () => feeConfigsService.listFeeTypes(),
    enabled: canReadFeeConfigs,
  })
  const feePackagesQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'packages'],
    queryFn: () => feeConfigsService.listFeePackages(),
    enabled: computed(() => canReadFeeConfigs.value && canCreateBills.value),
  })
  const academicYearsQuery = useQuery({
    queryKey: ['finance', 'references', 'academic-years'],
    queryFn: () => referencesService.listAcademicYears(),
    enabled: computed(() => canReadReferences.value && canCreateBills.value),
  })
  const semestersQuery = useQuery({
    queryKey: ['finance', 'references', 'semesters'],
    queryFn: () => referencesService.listSemesters(),
    enabled: computed(() => canReadReferences.value && canCreateBills.value),
  })
  const studentsQuery = useQuery({
    queryKey: ['finance', 'references', 'students', 'all'],
    queryFn: () => referencesService.searchStudents(),
    enabled: canReadReferences,
  })
  const applicantsQuery = useQuery({
    queryKey: ['finance', 'references', 'applicants', 'all'],
    queryFn: () => referencesService.searchApplicants(),
    enabled: canReadReferences,
  })
  const billsQuery = useQuery({
    queryKey: ['finance', 'bills', 'payable', selectedPayerUserId],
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
    queryKey: ['finance', 'payments', 'by-payer', selectedPayerUserId],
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
