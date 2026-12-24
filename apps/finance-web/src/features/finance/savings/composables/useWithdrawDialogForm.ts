import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import {
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useForm } from '@mts241alikhlash/ui/form'
import type {
  CashAccountItem,
  StudentRefItem,
  StudentSavingsAccountItem,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { createWithdrawSavingsSchema } from '../schemas/savingsSchemas'
import { savingsService } from '../services/savingsService'
import { queryKeys } from '@/shared/queryKeys'

export function useWithdrawDialogForm(
  props: {
    open: boolean
    students: StudentRefItem[]
    accountsByUserId: ReadonlyMap<string, StudentSavingsAccountItem>
    cashAccounts: CashAccountItem[]
    canReadSavings: boolean
    fixedUserId?: string
    fixedBalance?: number
  },
  onSubmitPayload: (payload: WithdrawSavingsPayload) => void,
) {
  const studentOptions = computed(() => {
    const seen = new Set<string>()
    const options: { value: string; label: string }[] = []
    for (const account of props.accountsByUserId.values()) {
      seen.add(account.userId)
      options.push({
        value: account.userId,
        label: `${account.studentName ?? account.userId}${account.studentNis ? ` (${account.studentNis})` : ''} · ${formatRupiah(account.currentBalance)}`,
      })
    }
    for (const student of props.students) {
      if (seen.has(student.userId)) continue
      options.push({
        value: student.userId,
        label: `${student.fullName?.trim() || student.nis} (${student.nis})`,
      })
    }
    return options
  })

  const cashAccountOptions = computed(() =>
    props.cashAccounts
      .filter((item) => item.isActive)
      .map((item) => ({
        value: item.id,
        label: `${item.code} - ${item.name}`,
      })),
  )

  const defaultCashAccountId = computed(
    () =>
      props.cashAccounts.find((item) => item.isActive && item.isDefault)?.id ??
      findActive(props.cashAccounts)?.id ??
      '',
  )

  const selectedUserId = ref(props.fixedUserId ?? '')

  const studentBalanceQuery = useQuery({
    queryKey: queryKeys.savingsStudentBalance(selectedUserId),
    queryFn: () =>
      savingsService.listTransactions(selectedUserId.value, {
        page: 1,
        limit: 1,
      }),
    enabled: computed(
      () =>
        props.open &&
        props.canReadSavings &&
        props.fixedBalance === undefined &&
        Boolean(selectedUserId.value),
    ),
  })

  const currentBalance = computed(() => {
    if (props.fixedBalance !== undefined) return props.fixedBalance
    const userId = selectedUserId.value
    if (!userId) return null
    const fromQuery = studentBalanceQuery.data.value?.meta.currentBalance
    if (fromQuery !== undefined) return fromQuery
    return props.accountsByUserId.get(userId)?.currentBalance ?? null
  })

  const balanceUnavailable = computed(
    () =>
      props.fixedBalance === undefined &&
      !props.canReadSavings &&
      currentBalance.value === null,
  )

  const validationSchema = createWithdrawSavingsSchema(
    () => currentBalance.value,
  )

  const { handleSubmit, resetForm, values, setFieldValue } = useForm({
    validationSchema,
    initialValues: {
      userId: props.fixedUserId ?? '',
      transactionDate: todayWib(),
      cashAccountId: defaultCashAccountId.value,
      amount: 0,
      note: '',
    },
  })

  watch(defaultCashAccountId, (nextDefault) => {
    if (props.open && !values.cashAccountId && nextDefault) {
      setFieldValue('cashAccountId', nextDefault, false)
    }
  })

  watch(
    () => props.open,
    (isOpen) => {
      if (!isOpen) return
      const nextUserId = props.fixedUserId ?? ''
      selectedUserId.value = nextUserId
      resetForm({
        values: {
          userId: nextUserId,
          transactionDate: todayWib(),
          cashAccountId: defaultCashAccountId.value,
          amount: 0,
          note: '',
        },
      })
    },
    { immediate: true },
  )

  function handleStudentChange(nextValue: string | null | undefined) {
    const nextUserId = nextValue ?? ''
    selectedUserId.value = nextUserId
    setFieldValue('userId', nextUserId)
  }

  const onSubmit = handleSubmit((form) => {
    onSubmitPayload({
      userId: form.userId,
      transactionDate: form.transactionDate,
      cashAccountId: form.cashAccountId,
      amount: Number(form.amount),
      note: form.note?.trim() || null,
    })
  })

  return {
    studentOptions,
    cashAccountOptions,
    studentBalanceQuery,
    currentBalance,
    balanceUnavailable,
    values,
    handleStudentChange,
    onSubmit,
  }
}
