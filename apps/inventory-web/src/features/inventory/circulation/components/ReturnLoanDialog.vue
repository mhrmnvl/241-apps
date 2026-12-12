<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Pengembalian Aset ({{ loan?.loanNumber }})</DialogTitle>
        <DialogDescription>
          Periksa dan catat kondisi fisik setiap unit yang dikembalikan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="metadataState.errorMessage.value"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>
            {{ metadataState.errorMessage.value }}
          </AlertDescription>
        </Alert>

        <Alert
          v-if="validationError"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ validationError }}</AlertDescription>
        </Alert>

        <div
          v-for="(item, index) in items"
          :key="item.unitId"
          class="space-y-3 rounded-lg border p-4"
        >
          <p class="text-sm font-medium">{{ unitLabel(index) }}</p>

          <div class="space-y-2">
            <Label>Kondisi Saat Dikembalikan</Label>
            <Select
              :model-value="item.returnedConditionId"
              :disabled="isBlocked"
              @update:model-value="
                item.returnedConditionId = String($event ?? '')
              "
            >
              <SelectTrigger class="w-full">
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
          </div>

          <div class="space-y-2">
            <Label>Catatan Pengembalian (Opsional)</Label>
            <Input
              v-model="item.notes"
              placeholder="Catatan kerusakan atau kelengkapan"
              :disabled="isBlocked"
            />
          </div>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="isBlocked"
          @click="handleConfirm"
        >
          {{ isSubmitting ? 'Memproses...' : 'Konfirmasi Pengembalian' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
