<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { FormDialog } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { buildReturnLoanInput } from '../schemas/circulationSchemas'
import type { ReturnLoanDraftItem } from '../schemas/circulationSchemas'
import type { InventoryLoan, ReturnLoanInput } from '../types'

const props = defineProps<{
  open: boolean
  loan: InventoryLoan | null
  isSubmitting: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { loanId: string; data: ReturnLoanInput }]
}>()

const metadataState = useInventoryMetadata({ requireRead: () => props.open })
const items = ref<ReturnLoanDraftItem[]>([])
const validationError = ref<string | null>(null)

watch(
  () => [props.open, props.loan] as const,
  ([isOpen, loan]) => {
    if (!isOpen || !loan) return
    validationError.value = null
    items.value = loan.items.map((item) => ({
      unitId: item.unitId,
      returnedConditionId: item.unit?.conditionId ?? '',
      notes: '',
    }))
  },
  { immediate: true },
)

const isBlocked = computed(
  () =>
    props.isSubmitting ||
    Boolean(metadataState.errorMessage.value) ||
    metadataState.metadata.value.conditions.length === 0,
)

function unitLabel(index: number): string {
  const item = props.loan?.items[index]
  if (!item?.unit) return `Unit #${index + 1}`
  const assetName = item.unit.asset?.name
  return assetName
    ? `${assetName} (${item.unit.unitNumber})`
    : item.unit.unitNumber
}

function handleConfirm() {
  if (!props.loan) return
  const result = buildReturnLoanInput(items.value)
  if (!result.ok) {
    validationError.value = result.error
    return
  }
  validationError.value = null
  emit('submit', { loanId: props.loan.id, data: result.payload })
}
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Pengembalian Aset (${loan?.loanNumber ?? '-'})`"
    description="Periksa dan catat kondisi fisik setiap unit yang dikembalikan."
    submit-label="Konfirmasi Pengembalian"
    submitting-label="Memproses..."
    :submitting="isSubmitting"
    :submit-disabled="isBlocked"
    :error-message="metadataState.errorMessage.value ?? validationError"
    @update:open="emit('update:open', $event)"
    @submit="handleConfirm"
  >
    <fieldset
      v-for="(item, index) in items"
      :key="item.unitId"
      class="space-y-4 rounded-lg border p-4"
    >
      <legend class="px-1 text-sm font-medium">{{ unitLabel(index) }}</legend>

      <FloatingLabelField
        label="Kondisi saat dikembalikan"
        :for="`return-condition-${item.unitId}`"
        required
        :floating="Boolean(item.returnedConditionId)"
      >
        <Select
          :model-value="item.returnedConditionId"
          :disabled="isBlocked"
          @update:model-value="item.returnedConditionId = String($event ?? '')"
        >
          <SelectTrigger
            :id="`return-condition-${item.unitId}`"
            class="w-full"
          >
            <SelectValue placeholder="Pilih kondisi" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="cond in metadataState.metadata.value.conditions"
              :key="cond.id"
              :value="cond.id"
            >
              {{ cond.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <FloatingLabelField
        label="Catatan pengembalian"
        :for="`return-notes-${item.unitId}`"
        :floating="Boolean(item.notes)"
      >
        <Input
          :id="`return-notes-${item.unitId}`"
          v-model="item.notes"
          :disabled="isBlocked"
        />
      </FloatingLabelField>
    </fieldset>
  </FormDialog>
</template>
