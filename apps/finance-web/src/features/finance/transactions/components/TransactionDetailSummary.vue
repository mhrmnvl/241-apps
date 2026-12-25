<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { ActionTrail } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  CASH_TRANSACTION_STATUS_LABELS,
  CASH_TRANSACTION_STATUS_VARIANTS,
  CATEGORY_DIRECTION_LABELS,
} from '../../shared/config'
import type {
  CashAccountItem,
  CashTransactionItem,
  FundItem,
} from '../../shared/types'

defineProps<{
  transaction: CashTransactionItem
  cashAccountsById: ReadonlyMap<string, CashAccountItem>
  fundsById: ReadonlyMap<string, FundItem>
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">No. Bukti</dt>
      <dd class="font-medium tabular-nums">
        {{ transaction.documentNumber }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Tanggal</dt>
      <dd class="font-medium tabular-nums">
        {{ formatDate(transaction.transactionDate) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Arah</dt>
      <dd class="font-medium">
        {{ CATEGORY_DIRECTION_LABELS[transaction.direction] }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Nominal</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(transaction.amount) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Status</dt>
      <dd>
        <Badge :variant="CASH_TRANSACTION_STATUS_VARIANTS[transaction.status]">
          {{ CASH_TRANSACTION_STATUS_LABELS[transaction.status] }}
        </Badge>
      </dd>
    </div>
  </dl>

  <ActionTrail
    :actions="[
      ['Dibuat', transaction.createdByName, transaction.createdAt],
      ['Disetujui', transaction.approvedByName, transaction.approvedAt],
      ['Dibatalkan', transaction.voidedByName, transaction.voidedAt],
    ]"
  />

  <Alert
    v-if="transaction.rejectionReason"
    variant="destructive"
  >
    <AlertDescription>
      Alasan Penolakan: {{ transaction.rejectionReason }}
    </AlertDescription>
  </Alert>

  <Alert v-if="transaction.voidReason">
    <AlertDescription>
      Alasan Pembatalan: {{ transaction.voidReason }}
    </AlertDescription>
  </Alert>

  <div class="grid gap-3 sm:grid-cols-2">
    <div>
      <p class="text-control text-muted-foreground">Akun Kas / Bank</p>
      <p class="font-medium">
        {{
          cashAccountsById.get(transaction.cashAccountId)?.name ??
          transaction.cashAccountId
        }}
      </p>
    </div>
    <div>
      <p class="text-control text-muted-foreground">Pos Dana</p>
      <p class="font-medium">
        {{ fundsById.get(transaction.fundId)?.name ?? transaction.fundId }}
      </p>
    </div>
    <div>
      <p class="text-control text-muted-foreground">Pihak Terkait</p>
      <p class="font-medium">{{ transaction.counterparty || '-' }}</p>
    </div>
    <div>
      <p class="text-control text-muted-foreground">Uraian</p>
      <p class="font-medium">{{ transaction.description }}</p>
    </div>
  </div>
</template>
