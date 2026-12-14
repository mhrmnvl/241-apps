<script setup lang="ts">
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type {
  AccountItem,
  CashAccountItem,
  FundItem,
  PostManualJournalPayload,
} from '../../shared/types'
import ManualJournalForm from './ManualJournalForm.vue'

defineProps<{
  open: boolean
  accounts: AccountItem[]
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: PostManualJournalPayload]
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="manual-journal-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Buat Jurnal Penyesuaian Manual</DialogTitle>
        <DialogDescription>
          Catat jurnal berpasangan minimal dua baris dengan total Debit sama
          dengan Kredit.
        </DialogDescription>
      </DialogHeader>

      <ManualJournalForm
        v-if="open"
        :accounts="accounts"
        :cash-accounts="cashAccounts"
        :funds="funds"
        :submitting="submitting"
        :error-message="errorMessage"
        @cancel="emit('update:open', false)"
        @submit="emit('submit', $event)"
      />
    </DialogContent>
  </Dialog>
</template>
