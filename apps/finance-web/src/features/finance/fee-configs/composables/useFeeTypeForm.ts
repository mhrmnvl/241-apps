import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useForm } from '@mts241alikhlash/ui/form'
import { fundsService } from '../../settings/services/fundsService'
import { isOperationalFund } from '../../shared/format'
import type {
  AccountItem,
  CreateFeeTypePayload,
  FeeTypeItem,
  FundItem,
  UpdateFeeTypePayload,
} from '../../shared/types'
import { createFeeTypeFormSchema } from '../schemas/feeConfigSchemas'
import { queryKeys } from '@/shared/queryKeys'

interface FeeTypeFormProps {
  open: boolean
  funds: FundItem[]
  accounts: AccountItem[]
  editing: FeeTypeItem | null
}

export function useFeeTypeForm(
  props: FeeTypeFormProps,
  callbacks: {
    onCreate: (payload: CreateFeeTypePayload) => void
    onUpdate: (payload: { id: string; data: UpdateFeeTypePayload }) => void
  },
) {
  const fundsById = computed(
    () => new Map(props.funds.map((fund) => [fund.id, fund])),
  )

  const operationalFundOptions = computed(() =>
    props.funds
      .filter(
        (fund) =>
          isOperationalFund(fund) &&
          (fund.isActive || fund.id === props.editing?.fundId),
      )
      .map((fund) => ({
        value: fund.id,
        label: `${fund.code} - ${fund.name}`,
      })),
  )

  const receivableCoaOptions = computed(() =>
    props.accounts
      .filter(
        (acc) =>
          acc.type === 'ASSET' &&
          acc.isPosting &&
          (acc.isActive || acc.id === props.editing?.receivableCoaId),
      )
      .map((acc) => ({
        value: acc.id,
        label: `${acc.code} - ${acc.name}`,
      })),
  )

  const revenueCoaOptions = computed(() =>
    props.accounts
      .filter(
        (acc) =>
          acc.type === 'REVENUE' &&
          acc.isPosting &&
          (acc.isActive || acc.id === props.editing?.revenueCoaId),
      )
      .map((acc) => ({
        value: acc.id,
        label: `${acc.code} - ${acc.name}`,
      })),
  )

  const validationSchema = createFeeTypeFormSchema(() => fundsById.value)

  const { handleSubmit, resetForm, values, setFieldValue } = useForm({
    validationSchema,
    initialValues: {
      code: '',
      name: '',
      fundId: '',
      categoryId: '',
      receivableCoaId: '',
      revenueCoaId: '',
      billingCycle: 'MONTHLY' as FeeTypeItem['billingCycle'],
      defaultAmount: 0,
      isActive: true,
    },
  })

  const selectedFundId = computed(() => values.fundId)
  const categoriesQuery = useQuery({
    queryKey: queryKeys.fundCategories(selectedFundId),
    queryFn: () => fundsService.listCategories(selectedFundId.value),
    enabled: computed(() => props.open && Boolean(selectedFundId.value)),
  })

  const inflowCategoryOptions = computed(() =>
    (categoriesQuery.data.value ?? [])
      .filter(
        (cat) =>
          cat.direction === 'INFLOW' &&
          (cat.isActive || cat.id === props.editing?.categoryId),
      )
      .map((cat) => ({
        value: cat.id,
        label: `${cat.code} - ${cat.name}`,
        coaAccountId: cat.coaAccountId,
      })),
  )

  watch(
    () => [props.open, props.editing] as const,
    ([isOpen, editing]) => {
      if (!isOpen) return
      resetForm({
        values: {
          code: editing?.code ?? '',
          name: editing?.name ?? '',
          fundId: editing?.fundId ?? '',
          categoryId: editing?.categoryId ?? '',
          receivableCoaId: editing?.receivableCoaId ?? '',
          revenueCoaId: editing?.revenueCoaId ?? '',
          billingCycle: editing?.billingCycle ?? 'MONTHLY',
          defaultAmount: editing?.defaultAmount ?? 0,
          isActive: editing?.isActive ?? true,
        },
      })
    },
    { immediate: true },
  )

  function handleFundChange(nextValue: string | null | undefined) {
    const nextFundId = nextValue ?? ''
    if (nextFundId !== values.fundId) {
      setFieldValue('categoryId', '')
    }
    setFieldValue('fundId', nextFundId)
  }

  function handleCategoryChange(nextValue: string | null | undefined) {
    const nextCategoryId = nextValue ?? ''
    setFieldValue('categoryId', nextCategoryId)
    if (!nextCategoryId || values.revenueCoaId) return
    const selectedCategory = inflowCategoryOptions.value.find(
      (cat) => cat.value === nextCategoryId,
    )
    if (
      selectedCategory &&
      revenueCoaOptions.value.some(
        (acc) => acc.value === selectedCategory.coaAccountId,
      )
    ) {
      setFieldValue('revenueCoaId', selectedCategory.coaAccountId)
    }
  }

  const onSubmit = handleSubmit((form) => {
    const payload = {
      code: form.code.trim(),
      name: form.name.trim(),
      fundId: form.fundId,
      categoryId: form.categoryId,
      receivableCoaId: form.receivableCoaId,
      revenueCoaId: form.revenueCoaId,
      billingCycle: form.billingCycle,
      defaultAmount: Number(form.defaultAmount) || 0,
      isActive: form.isActive,
    }
    if (props.editing) {
      callbacks.onUpdate({ id: props.editing.id, data: payload })
      return
    }
    callbacks.onCreate(payload)
  })

  return {
    values,
    setFieldValue,
    operationalFundOptions,
    receivableCoaOptions,
    revenueCoaOptions,
    inflowCategoryOptions,
    handleFundChange,
    handleCategoryChange,
    onSubmit,
  }
}
