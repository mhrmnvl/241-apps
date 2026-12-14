import { computed, ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type {
  CreateFeePackagePayload,
  FeePackageItem,
  FeeTypeItem,
  UpdateFeePackagePayload,
} from '../../shared/types'
import {
  type FeePackageDraftItem,
  feePackageFormSchema,
} from '../schemas/feeConfigSchemas'

interface FeePackageFormProps {
  open: boolean
  feeTypes: FeeTypeItem[]
  editing: FeePackageItem | null
}

let keyCounter = 0
function createItemKey(): string {
  keyCounter += 1
  return `pkg-item-${keyCounter}`
}

function emptyItem(): FeePackageDraftItem {
  return { feeTypeId: '', amount: 0 }
}

export function useFeePackageForm(
  props: FeePackageFormProps,
  callbacks: {
    onCreate: (payload: CreateFeePackagePayload) => void
    onUpdate: (payload: { id: string; data: UpdateFeePackagePayload }) => void
  },
) {
  const feeTypeById = computed(
    () => new Map(props.feeTypes.map((ft) => [ft.id, ft])),
  )

  const activeFeeTypeOptions = computed(() => {
    const editingIds = new Set(
      props.editing?.items.map((item) => item.feeTypeId) ?? [],
    )
    return props.feeTypes
      .filter((ft) => ft.isActive || editingIds.has(ft.id))
      .map((ft) => ({
        value: ft.id,
        label: `${ft.code} - ${ft.name}`,
      }))
  })

  const itemKeys = ref<string[]>([createItemKey()])

  const { handleSubmit, resetForm, values, errors, setFieldValue } = useForm({
    validationSchema: feePackageFormSchema,
    initialValues: {
      code: '',
      name: '',
      description: '',
      maxInstallmentSemesters: 1,
      isActive: true,
      items: [emptyItem()],
    },
  })

  watch(
    () => [props.open, props.editing] as const,
    ([isOpen, editing]) => {
      if (!isOpen) return
      const items = editing?.items.length
        ? [...editing.items]
            .sort((a, b) => a.sortOrder - b.sortOrder)
            .map((item) => ({ feeTypeId: item.feeTypeId, amount: item.amount }))
        : [emptyItem()]
      itemKeys.value = items.map(() => createItemKey())
      resetForm({
        values: {
          code: editing?.code ?? '',
          name: editing?.name ?? '',
          description: editing?.description ?? '',
          maxInstallmentSemesters: editing?.maxInstallmentSemesters ?? 1,
          isActive: editing?.isActive ?? true,
          items,
        },
      })
    },
    { immediate: true },
  )

  const totalAmount = computed(() =>
    (values.items ?? []).reduce(
      (sum, item) => sum + (Number(item.amount) || 0),
      0,
    ),
  )

  function addItem() {
    itemKeys.value = [...itemKeys.value, createItemKey()]
    setFieldValue('items', [...(values.items ?? []), emptyItem()], false)
  }

  function removeItem(index: number) {
    if ((values.items ?? []).length <= 1) return
    itemKeys.value = itemKeys.value.filter((_, idx) => idx !== index)
    setFieldValue(
      'items',
      (values.items ?? []).filter((_, idx) => idx !== index),
      false,
    )
  }

  function handleSelectFeeType(payload: {
    index: number
    feeTypeId: string
    apply: (value: string) => void
  }) {
    payload.apply(payload.feeTypeId)
    const selected = feeTypeById.value.get(payload.feeTypeId)
    const currentAmount = Number(values.items?.[payload.index]?.amount) || 0
    if (selected && selected.defaultAmount > 0 && currentAmount === 0) {
      const next = (values.items ?? []).map((item, idx) =>
        idx === payload.index
          ? { feeTypeId: payload.feeTypeId, amount: selected.defaultAmount }
          : item,
      )
      setFieldValue('items', next, false)
    }
  }

  const onSubmit = handleSubmit((form) => {
    const payload = {
      code: form.code.trim(),
      name: form.name.trim(),
      description: form.description?.trim() || null,
      maxInstallmentSemesters: form.maxInstallmentSemesters,
      isActive: form.isActive,
      items: form.items.map((item, index) => ({
        feeTypeId: item.feeTypeId,
        amount: Number(item.amount),
        sortOrder: index,
      })),
    }

    if (props.editing) {
      callbacks.onUpdate({ id: props.editing.id, data: payload })
      return
    }
    callbacks.onCreate(payload)
  })

  return {
    values,
    errors,
    setFieldValue,
    itemKeys,
    activeFeeTypeOptions,
    totalAmount,
    addItem,
    removeItem,
    handleSelectFeeType,
    onSubmit,
  }
}
