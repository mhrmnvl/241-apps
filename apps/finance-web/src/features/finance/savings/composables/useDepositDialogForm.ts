import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type {
  CashAccountItem,
  DepositSavingsPayload,
  StudentRefItem,
} from '../../shared/types'
import { depositSavingsSchema } from '../schemas/savingsSchemas'

export function useDepositDialogForm(
  props: {
    open: boolean
    students: StudentRefItem[]
    cashAccounts: CashAccountItem[]
    fixedUserId?: string
  },
  onSubmitPayload: (payload: DepositSavingsPayload) => void,
) {
  const studentOptions = computed(() =>
    props.students.map((student) => ({
      value: student.userId,
      label: `${student.fullName?.trim() || student.nis} (${student.nis})`,
    })),
  )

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

  const { handleSubmit, resetForm, values, setFieldValue } = useForm({
    validationSchema: depositSavingsSchema,
    initialValues: {
      userId: props.fixedUserId ?? '',
      transactionDate: todayWib(),
      cashAccountId: defaultCashAccountId.value,
      amount: 0,
      isOpeningBalance: false,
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
      resetForm({
        values: {
          userId: props.fixedUserId ?? '',
          transactionDate: todayWib(),
          cashAccountId: defaultCashAccountId.value,
          amount: 0,
          isOpeningBalance: false,
          note: '',
        },
      })
    },
    { immediate: true },
  )

  function handleStudentChange(nextValue: string | null | undefined) {
    setFieldValue('userId', nextValue ?? '')
  }

  const onSubmit = handleSubmit((form) => {
    onSubmitPayload({
      userId: form.userId,
      transactionDate: form.transactionDate,
      cashAccountId: form.cashAccountId,
      amount: Number(form.amount),
      isOpeningBalance: form.isOpeningBalance,
      note: form.note?.trim() || null,
    })
  })

  return {
    studentOptions,
    cashAccountOptions,
    values,
    setFieldValue,
    handleStudentChange,
    onSubmit,
  }
}
