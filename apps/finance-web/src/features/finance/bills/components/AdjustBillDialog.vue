<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { AdjustBillPayload, BillLineItem } from '../../shared/types'
import { createAdjustBillSchema } from '../schemas/billSchemas'
import AdjustBillFields from './AdjustBillFields.vue'

const props = defineProps<{
  open: boolean
  items: BillLineItem[]
  initialItemId?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: AdjustBillPayload]
}>()

const adjustableItems = computed(() =>
  props.items.filter((item) => !item.isVoided && item.remainingAmount > 0),
)

const itemsById = computed(
  () => new Map(adjustableItems.value.map((item) => [item.id, item])),
)

const validationSchema = createAdjustBillSchema(() => itemsById.value)

const { handleSubmit, resetForm, values } = useForm({
  validationSchema,
  initialValues: {
    kind: 'WAIVER' as AdjustBillPayload['kind'],
    itemId: '',
    amount: 0,
    adjustmentDate: todayWib(),
    reason: '',
  },
})

const selectedItem = computed(() =>
  values.itemId ? (itemsById.value.get(values.itemId) ?? null) : null,
)

watch(
  () => [props.open, props.initialItemId] as const,
  ([isOpen, initialItemId]) => {
    if (!isOpen) return
    const defaultItem =
      (initialItemId && itemsById.value.has(initialItemId)
        ? initialItemId
        : adjustableItems.value[0]?.id) ?? ''
    resetForm({
      values: {
        kind: 'WAIVER',
        itemId: defaultItem,
        amount: 0,
        adjustmentDate: todayWib(),
        reason: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const adjustmentDate = form.adjustmentDate?.trim()
  emit('submit', {
    kind: form.kind,
    itemId: form.itemId,
    amount: Number(form.amount),
    reason: form.reason.trim(),
    ...(adjustmentDate ? { adjustmentDate } : {}),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Koreksi Tagihan (Potongan / Hapus Buku)"
    description="Kurangi sisa item tagihan melalui potongan keringanan atau penghapusan piutang tak tertagih."
    data-testid="adjust-bill-dialog"
    submit-label="Simpan Koreksi"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <AdjustBillFields
      :adjustable-items="adjustableItems"
      :selected-item="selectedItem"
      :submitting="submitting"
    />
  </FormDialog>
</template>
