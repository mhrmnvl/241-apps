<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker } from '@mts241alikhlash/ui'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type {
  CashAccountItem,
  TransferConfirmationItem,
} from '../../shared/types'

defineProps<{
  confirmation: TransferConfirmationItem
  activeAccounts: readonly CashAccountItem[]
  submitting?: boolean
}>()

const cashAccountId = defineModel<string>('cashAccountId', { required: true })
const paymentDate = defineModel<string>('paymentDate', { required: true })
</script>

<template>
  <dl class="grid gap-2 rounded-md border bg-muted/30 p-3 sm:grid-cols-2">
    <div>
      <dt class="text-xs text-muted-foreground">Santri / Pendaftar</dt>
      <dd class="text-control font-medium">
        {{ confirmation.payerName || '-' }}
        <span
          v-if="confirmation.payerCode"
          class="text-muted-foreground tabular-nums"
        >
          ({{ confirmation.payerCode }})
        </span>
      </dd>
    </div>
    <div>
      <dt class="text-xs text-muted-foreground">Nominal Diajukan</dt>
      <dd class="text-control font-semibold tabular-nums">
        {{ formatRupiah(confirmation.amount) }}
      </dd>
    </div>
  </dl>

  <div class="grid gap-4 sm:grid-cols-2">
    <div class="space-y-1.5">
      <Label for="approve-cash-account">Akun Kas / Bank Penerima</Label>
      <Select v-model="cashAccountId">
        <SelectTrigger id="approve-cash-account">
          <SelectValue placeholder="Pilih akun kas/bank" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="account in activeAccounts"
            :key="account.id"
            :value="account.id"
          >
            {{ account.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>

    <div class="space-y-1.5">
      <Label for="approve-payment-date">Tanggal Pembayaran</Label>
      <DatePicker
        id="approve-payment-date"
        v-model="paymentDate"
        :disabled="submitting"
      />
    </div>
  </div>
</template>
