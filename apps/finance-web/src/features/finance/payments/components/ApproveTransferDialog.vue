<script setup lang="ts">
import { toDateInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, reactive, ref, watch } from 'vue'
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
import { Label } from '@mts241alikhlash/ui/label'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  ApproveTransferConfirmationPayload,
  CashAccountItem,
  TransferConfirmationItem,
} from '../../shared/types'
import ApproveTransferAllocations from './ApproveTransferAllocations.vue'
import ApproveTransferHeaderFields from './ApproveTransferHeaderFields.vue'

const props = defineProps<{
  open: boolean
  confirmation: TransferConfirmationItem | null
  cashAccounts: readonly CashAccountItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; body: ApproveTransferConfirmationPayload }]
}>()

const cashAccountId = ref('')
const paymentDate = ref(todayWib())
const note = ref('')
const localError = ref<string | null>(null)
const amountMap = reactive<Record<string, number>>({})

const activeAccounts = computed(() =>
  props.cashAccounts.filter(
    (account) => account.isActive && account.type === 'BANK',
  ),
)

watch(
  () => [props.open, props.confirmation] as const,
  ([isOpen, item]) => {
    if (!isOpen || !item) return
    cashAccountId.value = item.targetCashAccountId
    paymentDate.value = toDateInput(item.transferDate) || todayWib()
    note.value = item.note ?? ''
    localError.value = null
    for (const key of Object.keys(amountMap)) delete amountMap[key]
    for (const line of item.items) {
      amountMap[line.billItemId] = line.amount
    }
  },
  { immediate: true },
)

const totalApproved = computed(() =>
  (props.confirmation?.items ?? []).reduce(
    (sum, line) => sum + (Number(amountMap[line.billItemId]) || 0),
    0,
  ),
)

function handleUpdateAmount(payload: { billItemId: string; amount: number }) {
  amountMap[payload.billItemId] = payload.amount
}

function handleConfirm() {
  if (!props.confirmation) return
  localError.value = null
  const allocations = props.confirmation.items
    .map((line) => ({
      billId: line.billId,
      billItemId: line.billItemId,
      amount: Number(amountMap[line.billItemId]) || 0,
    }))
    .filter((alloc) => alloc.amount > 0)

  if (allocations.length === 0) {
    localError.value =
      'Minimal satu alokasi tagihan harus bernilai lebih dari Rp 0.'
    return
  }

  if (allocations.some((alloc) => !Number.isInteger(alloc.amount))) {
    localError.value = 'Nominal alokasi harus berupa bilangan bulat.'
    return
  }

  emit('submit', {
    id: props.confirmation.id,
    body: {
      cashAccountId:
        cashAccountId.value || props.confirmation.targetCashAccountId,
      paymentDate: paymentDate.value || undefined,
      allocations,
      note: note.value.trim() || null,
    },
  })
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="submitting"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="approve-transfer-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          Verifikasi &amp; Terima Transfer{{
            confirmation ? ` (${confirmation.confirmationNumber})` : ''
          }}
        </DialogTitle>
        <DialogDescription>
          Periksa mutasi bank lalu konfirmasi agar pembayaran otomatis diposting
          dan kuitansi diterbitkan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody
        v-if="confirmation"
        class="space-y-4"
      >
        <Alert
          v-if="errorMessage || localError"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage || localError }}</AlertDescription>
        </Alert>

        <ApproveTransferHeaderFields
          v-model:cash-account-id="cashAccountId"
          v-model:payment-date="paymentDate"
          :confirmation="confirmation"
          :active-accounts="activeAccounts"
          :submitting="submitting"
        />

        <ApproveTransferAllocations
          :items="confirmation.items"
          :amount-map="amountMap"
          :total-approved="totalApproved"
          :submitting="submitting"
          @update-amount="handleUpdateAmount"
        />

        <div class="space-y-1.5">
          <Label for="approve-transfer-note">Catatan</Label>
          <Textarea
            id="approve-transfer-note"
            v-model="note"
            rows="2"
            :disabled="submitting"
          />
        </div>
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
          type="button"
          :disabled="submitting"
          data-testid="confirm-approve-transfer-button"
          @click="handleConfirm"
        >
          {{ submitting ? 'Memproses...' : 'Terima & Posting Pembayaran' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
