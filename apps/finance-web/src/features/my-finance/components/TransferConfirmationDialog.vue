<script setup lang="ts">
import { computed } from 'vue'
import { DatePicker, FileDropzone } from '@mts241alikhlash/ui'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  MeBankAccountItem,
  StudentBillItem,
} from '@/features/finance/shared/types'
import type { CreateMeTransferConfirmationPayload } from '../api/myFinanceApi'
import { useTransferConfirmationForm } from '../composables/useTransferConfirmationForm'
import TransferConfirmationItemsList from './TransferConfirmationItemsList.vue'

const props = defineProps<{
  open: boolean
  bankAccounts: readonly MeBankAccountItem[]
  bills: readonly StudentBillItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateMeTransferConfirmationPayload]
}>()

const {
  targetCashAccountId,
  transferDate,
  note,
  proofFile,
  formError,
  selectedMap,
  amountMap,
  payableLines,
  totalTransfer,
  handleProofChange,
  clearProof,
  handleSubmit,
} = useTransferConfirmationForm({
  open: computed(() => props.open),
  bankAccounts: computed(() => props.bankAccounts),
  bills: computed(() => props.bills),
  onSubmit: (payload) => emit('submit', payload),
})
</script>

<template>
  <Dialog
    :open="open"
    :busy="submitting"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="transfer-confirmation-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Kirim Konfirmasi Transfer</DialogTitle>
        <DialogDescription>
          Pilih rekening tujuan, komponen tagihan yang dibayarkan, dan unggah
          bukti transfer untuk diverifikasi bendahara.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="errorMessage || formError"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage || formError }}</AlertDescription>
        </Alert>

        <div class="grid gap-4 sm:grid-cols-2">
          <div class="space-y-1.5">
            <Label for="transfer-bank-account">Rekening Bank Tujuan</Label>
            <Select
              v-model="targetCashAccountId"
              :disabled="submitting"
            >
              <SelectTrigger id="transfer-bank-account">
                <SelectValue placeholder="Pilih rekening bank" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="account in bankAccounts"
                  :key="account.id"
                  :value="account.id"
                >
                  {{ account.bankName || account.name }}
                  {{
                    account.accountNumber ? `· ${account.accountNumber}` : ''
                  }}
                </SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div class="space-y-1.5">
            <Label for="transfer-date-input">Tanggal Transfer</Label>
            <DatePicker
              id="transfer-date-input"
              v-model="transferDate"
              :disabled="submitting"
            />
          </div>
        </div>

        <TransferConfirmationItemsList
          :payable-lines="payableLines"
          :selected-map="selectedMap"
          :amount-map="amountMap"
          :total-transfer="totalTransfer"
          :submitting="submitting"
          @toggle-item="(id, checked) => (selectedMap[id] = checked)"
          @update-amount="(id, amount) => (amountMap[id] = amount)"
        />

        <div class="space-y-1.5">
          <Label>Bukti Transfer (PDF / JPG / PNG, maks. 5 MB)</Label>
          <FileDropzone
            accept=".pdf,.jpg,.jpeg,.png"
            hint="Format PDF, JPG, atau PNG (maks. 5 MB)"
            :file-name="proofFile?.name ?? null"
            :clearable="Boolean(proofFile)"
            :disabled="submitting"
            aria-label="Unggah bukti transfer"
            @change="handleProofChange"
            @clear="clearProof"
          />
        </div>

        <div class="space-y-1.5">
          <Label for="transfer-note-input">Catatan</Label>
          <Textarea
            id="transfer-note-input"
            v-model="note"
            rows="2"
            placeholder="Contoh: Transfer dari rekening a.n. Bapak Ahmad"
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
          :disabled="
            submitting || bankAccounts.length === 0 || payableLines.length === 0
          "
          data-testid="submit-transfer-confirmation-button"
          @click="handleSubmit"
        >
          {{ submitting ? 'Mengirim...' : 'Kirim' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
