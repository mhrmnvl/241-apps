<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="adjust-bill-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Koreksi Tagihan (Potongan / Hapus Buku)</DialogTitle>
        <DialogDescription>
          Kurangi sisa item tagihan melalui potongan keringanan atau penghapusan
          piutang tak tertagih.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <AdjustBillFields
            :adjustable-items="adjustableItems"
            :selected-item="selectedItem"
            :submitting="submitting"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan Koreksi' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
