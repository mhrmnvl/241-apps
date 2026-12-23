import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch, type ComputedRef } from 'vue'
import { isOperationalFund } from '../../shared/format'
import type {
  AccountItem,
  CashAccountItem,
  FundItem,
  PayrollRunIntegrationItem,
  PostPayrollRunPayload,
} from '../../shared/types'
import {
  createPayrollPostSchema,
  type PayrollAllocationRowState,
} from '../schemas/payrollSchema'

let nextAllocSeq = 1
function nextAllocKey(): string {
  return `payroll-alloc-${nextAllocSeq++}`
}

export function usePayrollPostForm(params: {
  open: ComputedRef<boolean>
  run: ComputedRef<PayrollRunIntegrationItem | null>
  cashAccounts: ComputedRef<CashAccountItem[]>
  accounts: ComputedRef<AccountItem[]>
  funds: ComputedRef<FundItem[]>
  submitting: ComputedRef<boolean>
  onSubmit: (payload: PostPayrollRunPayload) => void
}) {
  const cashAccountId = ref('')
  const transactionDate = ref(todayWib())
  const recoveryAccountCode = ref('5101')
  const allocations = ref<PayrollAllocationRowState[]>([])
  const validationError = ref<string | null>(null)

  const activeCashAccounts = computed(() =>
    params.cashAccounts.value.filter((item) => item.isActive),
  )

  const operationalFunds = computed(() =>
    params.funds.value.filter(
      (item) => item.isActive && isOperationalFund(item),
    ),
  )

  const recoveryAccounts = computed(() =>
    params.accounts.value.filter(
      (item) =>
        item.isActive &&
        item.isPosting &&
        (item.type === 'EXPENSE' || item.type === 'REVENUE'),
    ),
  )

  const isNegativeDelta = computed(() => (params.run.value?.deltaNet ?? 0) < 0)
  const targetAbsDelta = computed(() =>
    Math.abs(params.run.value?.deltaNet ?? 0),
  )

  const allocationTotal = computed(() =>
    allocations.value.reduce((acc, row) => acc + (Number(row.amount) || 0), 0),
  )

  const difference = computed(
    () => targetAbsDelta.value - allocationTotal.value,
  )

  const parsedValidation = computed(() =>
    createPayrollPostSchema({
      targetAbsDelta: targetAbsDelta.value,
      isNegativeDelta: isNegativeDelta.value,
    }).safeParse({
      cashAccountId: cashAccountId.value,
      transactionDate: transactionDate.value,
      recoveryAccountCode: isNegativeDelta.value
        ? recoveryAccountCode.value
        : undefined,
      allocations: allocations.value,
    }),
  )

  const canSubmit = computed(
    () =>
      !params.submitting.value &&
      Boolean(params.run.value) &&
      targetAbsDelta.value > 0 &&
      parsedValidation.value.success,
  )

  function resetFromProps() {
    validationError.value = null
    const preferredCash =
      activeCashAccounts.value.find((item) => item.isDefault) ??
      activeCashAccounts.value[0]
    cashAccountId.value = preferredCash?.id ?? ''
    transactionDate.value = todayWib()
    const preferredRecovery =
      recoveryAccounts.value.find((item) => item.code === '5101')?.code ??
      recoveryAccounts.value[0]?.code ??
      '5101'
    recoveryAccountCode.value = isNegativeDelta.value ? preferredRecovery : ''
    allocations.value = [
      {
        _key: nextAllocKey(),
        fundId: '',
        amount: targetAbsDelta.value,
      },
    ]
  }

  watch(
    [params.open, () => params.run.value?.id],
    ([isOpen]) => {
      if (isOpen && params.run.value) {
        resetFromProps()
      }
    },
    { immediate: true },
  )

  function addAllocationRow() {
    allocations.value = [
      ...allocations.value,
      { _key: nextAllocKey(), fundId: '', amount: 0 },
    ]
  }

  function removeAllocationRow(index: number) {
    if (allocations.value.length <= 1) return
    allocations.value = allocations.value.filter((_, idx) => idx !== index)
  }

  function updateRowFund(index: number, fundId: string) {
    allocations.value = allocations.value.map((row, idx) =>
      idx === index ? { ...row, fundId } : row,
    )
  }

  function updateRowAmount(
    index: number,
    raw: string | number | null | undefined,
  ) {
    const numeric = Number(raw ?? 0)
    allocations.value = allocations.value.map((row, idx) =>
      idx === index
        ? { ...row, amount: Number.isFinite(numeric) ? numeric : 0 }
        : row,
    )
  }

  function handleSubmit() {
    if (!params.run.value) return
    const check = parsedValidation.value
    if (!check.success) {
      validationError.value =
        check.error.issues[0]?.message ?? 'Periksa rincian alokasi gaji.'
      return
    }
    validationError.value = null
    const basePayload: PostPayrollRunPayload = {
      payrollRunId: params.run.value.id,
      cashAccountId: check.data.cashAccountId,
      transactionDate: check.data.transactionDate,
      allocations: check.data.allocations.map((line) => ({
        fundId: line.fundId,
        amount: line.amount,
      })),
    }
    if (isNegativeDelta.value) {
      params.onSubmit({
        ...basePayload,
        recoveryAccountCode: check.data.recoveryAccountCode,
      })
      return
    }
    params.onSubmit(basePayload)
  }

  return {
    cashAccountId,
    transactionDate,
    recoveryAccountCode,
    allocations,
    validationError,
    activeCashAccounts,
    operationalFunds,
    recoveryAccounts,
    isNegativeDelta,
    targetAbsDelta,
    allocationTotal,
    difference,
    canSubmit,
    addAllocationRow,
    removeAllocationRow,
    updateRowFund,
    updateRowAmount,
    handleSubmit,
  }
}
