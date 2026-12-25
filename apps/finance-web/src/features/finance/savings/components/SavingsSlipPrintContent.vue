<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  SAVINGS_TX_STATUS_LABELS,
  SAVINGS_TX_STATUS_VARIANTS,
  SAVINGS_TX_TYPE_LABELS,
  SAVINGS_TX_TYPE_VARIANTS,
} from '../../shared/config'
import type {
  SchoolUnitLetterhead,
  StudentSavingsTransactionItem,
} from '../../shared/types'

const props = defineProps<{
  transaction: StudentSavingsTransactionItem
  letterhead: SchoolUnitLetterhead | null
  studentName: string | null
  studentNis: string | null
  cashAccountName: string | null
}>()

const schoolName = computed(
  () => props.letterhead?.name?.trim() || 'MTs Persis 241 Al-Ikhlash',
)

const schoolCodesLine = computed(() => {
  const parts: string[] = []
  if (props.letterhead?.nsm) parts.push(`NSM: ${props.letterhead.nsm}`)
  if (props.letterhead?.npsn) parts.push(`NPSN: ${props.letterhead.npsn}`)
  return parts.join(' | ')
})

const printedDate = computed(() => formatDate(todayWib()))
</script>

<template>
  <div
    class="print-report space-y-4 text-foreground"
    data-testid="savings-slip-print-sheet"
  >
    <header class="border-b-2 border-foreground pb-2 text-center">
      <p class="text-lg font-semibold uppercase tracking-wide">
        {{ schoolName }}
      </p>
      <p
        v-if="letterhead?.address"
        class="text-control text-muted-foreground"
      >
        {{ letterhead.address }}
      </p>
      <p
        v-if="schoolCodesLine"
        class="text-control text-muted-foreground tabular-nums"
      >
        {{ schoolCodesLine }}
      </p>
    </header>

    <div class="flex flex-wrap items-start justify-between gap-2">
      <div>
        <h2 class="text-base font-semibold">SLIP TABUNGAN SANTRI</h2>
        <p class="text-control text-muted-foreground tabular-nums">
          No. Slip: {{ transaction.slipNumber }}
        </p>
      </div>
      <div class="flex flex-col items-end gap-1">
        <div class="flex items-center gap-2">
          <Badge :variant="SAVINGS_TX_TYPE_VARIANTS[transaction.type]">
            {{ SAVINGS_TX_TYPE_LABELS[transaction.type] }}
          </Badge>
          <Badge :variant="SAVINGS_TX_STATUS_VARIANTS[transaction.status]">
            {{ SAVINGS_TX_STATUS_LABELS[transaction.status] }}
          </Badge>
        </div>
        <span class="text-control text-muted-foreground tabular-nums">
          Dicetak: {{ printedDate }}
        </span>
      </div>
    </div>

    <Alert
      v-if="transaction.status === 'VOIDED'"
      variant="destructive"
    >
      <AlertDescription>
        Slip transaksi ini telah dibatalkan{{
          transaction.voidReason ? `: ${transaction.voidReason}` : '.'
        }}
      </AlertDescription>
    </Alert>

    <dl class="grid gap-3 rounded-md border bg-muted/30 p-3 sm:grid-cols-2">
      <div>
        <dt class="text-control text-muted-foreground">Nama Santri</dt>
        <dd class="font-medium">{{ studentName || '-' }}</dd>
      </div>
      <div>
        <dt class="text-control text-muted-foreground">NIS</dt>
        <dd class="font-medium tabular-nums">{{ studentNis || '-' }}</dd>
      </div>
      <div>
        <dt class="text-control text-muted-foreground">Tanggal Transaksi</dt>
        <dd class="font-medium tabular-nums">
          {{ formatDate(transaction.transactionDate) }}
        </dd>
      </div>
      <div>
        <dt class="text-control text-muted-foreground">Akun Kas / Bank</dt>
        <dd class="font-medium">
          {{ cashAccountName ?? transaction.cashAccountId }}
        </dd>
      </div>
      <div>
        <dt class="text-control text-muted-foreground">Nominal</dt>
        <dd class="font-semibold tabular-nums">
          {{ formatRupiah(transaction.amount) }}
        </dd>
      </div>
      <div>
        <dt class="text-control text-muted-foreground">
          Saldo Setelah Transaksi
        </dt>
        <dd class="font-semibold tabular-nums">
          {{ formatRupiah(transaction.balanceAfter) }}
        </dd>
      </div>
    </dl>

    <p
      v-if="transaction.note"
      class="text-control text-muted-foreground"
    >
      Catatan: {{ transaction.note }}
    </p>

    <div class="grid grid-cols-2 gap-6 pt-6 text-center text-control">
      <div>
        <p class="text-muted-foreground">Santri / Wali</p>
        <p class="mt-6 border-t border-border pt-1 font-medium">
          {{ studentName || '....................' }}
        </p>
      </div>
      <div>
        <p class="text-muted-foreground">Petugas Loket</p>
        <p class="mt-6 border-t border-border pt-1 font-medium">
          {{ transaction.processedByName || 'Bagian Keuangan' }}
        </p>
      </div>
    </div>
  </div>
</template>
