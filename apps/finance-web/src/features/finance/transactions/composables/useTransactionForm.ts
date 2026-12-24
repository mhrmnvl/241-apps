import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { toDateInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useForm } from '@mts241alikhlash/ui/form'
import { fundsService } from '../../settings/services/fundsService'
import { isOperationalFund } from '../../shared/format'
import type {
  CashAccountItem,
  CashTransactionItem,
  CreateCashTransactionPayload,
  FundItem,
  UpdateCashTransactionPayload,
} from '../../shared/types'
import {
  createTransactionFormSchema,
  validateProofFileSelection,
} from '../schemas/transactionSchema'
import { queryKeys } from '@/shared/queryKeys'

export function useTransactionForm(
  props: {
    editing: CashTransactionItem | null
    cashAccounts: CashAccountItem[]
    funds: FundItem[]
    canApprove: boolean
  },
  callbacks: {
    onCreate: (payload: {
      data: CreateCashTransactionPayload
      proofFile: File | null
    }) => void
    onUpdate: (payload: {
      id: string
      data: UpdateCashTransactionPayload
      proofFile: File | null
    }) => void
  },
) {
  const fundsById = computed(
    () => new Map(props.funds.map((fund) => [fund.id, fund])),
  )
  const operationalFundOptions = computed(() =>
    props.funds
      .filter((fund) => fund.isActive && isOperationalFund(fund))
      .map((fund) => ({
        value: fund.id,
        label: `${fund.code} - ${fund.name}`,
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

  const schema = createTransactionFormSchema(() => fundsById.value)
  const initialDirection: CashTransactionItem['direction'] =
    props.editing?.direction ?? 'OUTFLOW'

  const { handleSubmit, values, setFieldValue } = useForm({
    validationSchema: schema,
    initialValues: {
      direction: initialDirection,
      transactionDate: props.editing
        ? toDateInput(props.editing.transactionDate)
        : todayWib(),
      cashAccountId: props.editing?.cashAccountId ?? defaultCashAccountId.value,
      fundId: props.editing?.fundId ?? '',
      categoryId: props.editing?.categoryId ?? '',
      amount: props.editing?.amount ?? 0,
      counterparty: props.editing?.counterparty ?? '',
      description: props.editing?.description ?? '',
      submitImmediately: false,
      approveImmediately: false,
    },
  })

  const selectedFundId = computed(() => values.fundId || null)
  const categoriesQuery = useQuery({
    queryKey: queryKeys.fundCategories(selectedFundId),
    queryFn: () => fundsService.listCategories(selectedFundId.value!),
    enabled: computed(() => Boolean(selectedFundId.value)),
  })
  const categoryOptions = computed(() =>
    (categoriesQuery.data.value ?? [])
      .filter(
        (cat) =>
          cat.isActive &&
          cat.fundId === values.fundId &&
          cat.direction === values.direction,
      )
      .map((cat) => ({ value: cat.id, label: `${cat.code} - ${cat.name}` })),
  )

  const proofFile = ref<File | null>(null)
  const proofError = ref<string | null>(null)
  const confirmOverBudget = ref(false)

  watch(
    () => [values.fundId, values.direction] as const,
    ([nextFund, nextDir], [prevFund, prevDir]) => {
      if (nextDir === 'INFLOW') {
        setFieldValue('submitImmediately', false)
        setFieldValue('approveImmediately', false)
      }
      if ((nextFund !== prevFund || nextDir !== prevDir) && values.categoryId) {
        setFieldValue('categoryId', '')
      }
    },
  )

  watch(defaultCashAccountId, (nextDefault) => {
    if (!props.editing && !values.cashAccountId && nextDefault) {
      setFieldValue('cashAccountId', nextDefault)
    }
  })

  function handleProofChange(event: Event) {
    const input = event.target as HTMLInputElement
    const selected = input.files?.[0]
    input.value = ''
    if (!selected) return
    const validationError = validateProofFileSelection(selected)
    if (validationError) {
      proofError.value = validationError
      proofFile.value = null
      return
    }
    proofError.value = null
    proofFile.value = selected
  }

  function clearProof() {
    proofFile.value = null
    proofError.value = null
  }

  function handleApproveToggle(checked: boolean) {
    setFieldValue('approveImmediately', checked)
    if (checked) {
      setFieldValue('submitImmediately', false)
    }
  }

  const onSubmit = handleSubmit((form) => {
    if (proofError.value) return
    const counterparty = form.counterparty.trim() || null
    if (props.editing) {
      callbacks.onUpdate({
        id: props.editing.id,
        data: {
          transactionDate: form.transactionDate,
          cashAccountId: form.cashAccountId,
          fundId: form.fundId,
          categoryId: form.categoryId,
          amount: Number(form.amount),
          counterparty,
          description: form.description.trim(),
        },
        proofFile: proofFile.value,
      })
      return
    }

    const isOutflow = form.direction === 'OUTFLOW'
    callbacks.onCreate({
      data: {
        direction: form.direction,
        transactionDate: form.transactionDate,
        cashAccountId: form.cashAccountId,
        fundId: form.fundId,
        categoryId: form.categoryId,
        amount: Number(form.amount),
        counterparty,
        description: form.description.trim(),
        submitImmediately:
          isOutflow && !form.approveImmediately
            ? form.submitImmediately
            : false,
        approveImmediately:
          isOutflow && props.canApprove ? form.approveImmediately : false,
        confirmOverBudget: confirmOverBudget.value,
      },
      proofFile: proofFile.value,
    })
  })

  return {
    values,
    setFieldValue,
    operationalFundOptions,
    cashAccountOptions,
    categoryOptions,
    proofFile,
    proofError,
    confirmOverBudget,
    handleProofChange,
    clearProof,
    handleApproveToggle,
    onSubmit,
  }
}
