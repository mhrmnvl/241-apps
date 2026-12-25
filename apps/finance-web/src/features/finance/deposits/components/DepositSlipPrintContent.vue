<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  CASHIER_DEPOSIT_STATUS_LABELS,
  CASHIER_DEPOSIT_STATUS_VARIANTS,
} from '../../shared/config'
import type { CashierDepositDetailItem } from '../../shared/types'
import DepositSlipItemsTable from './DepositSlipItemsTable.vue'

const props = defineProps<{
  detail: CashierDepositDetailItem
}>()

const sourceSubtotals = computed(() => {
  let billPayment = 0
  let savingsDeposit = 0
  let cashInflow = 0
  for (const item of props.detail.deposit.items) {
    if (item.sourceType === 'BILL_PAYMENT') billPayment += item.amount
    else if (item.sourceType === 'SAVINGS_DEPOSIT')
      savingsDeposit += item.amount
    else cashInflow += item.amount
  }
  return { billPayment, savingsDeposit, cashInflow }
})

const schoolCodesLine = computed(() => {
  const parts: string[] = []
  if (props.detail.school.nsm) parts.push(`NSM: ${props.detail.school.nsm}`)
  if (props.detail.school.npsn) parts.push(`NPSN: ${props.detail.school.npsn}`)
  if (props.detail.school.phone) {
    parts.push(`Telp: ${props.detail.school.phone}`)
  }
  return parts.join(' | ')
})

const printedDate = computed(() => formatDate(todayWib()))
</script>

<template>
  <div
    class="print-report space-y-4 text-foreground"
    data-testid="deposit-slip-print-sheet"
  >
    <header class="border-b-2 border-foreground pb-2 text-center">
      <p class="text-lg font-semibold uppercase tracking-wide">
        {{ detail.school.name || 'MTs Persis 241 Al-Ikhlash' }}
      </p>
      <p
        v-if="detail.school.address"
        class="text-control text-muted-foreground"
      >
        {{ detail.school.address }}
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
        <h2 class="text-base font-semibold">
          BERITA ACARA / PENGANTAR SETORAN KASIR
        </h2>
        <p class="text-control text-muted-foreground tabular-nums">
          No. Setoran: {{ detail.deposit.depositNumber }}
        </p>
      </div>
      <div class="flex flex-col items-end gap-1">
        <Badge
          :variant="CASHIER_DEPOSIT_STATUS_VARIANTS[detail.deposit.status]"
        >
          {{ CASHIER_DEPOSIT_STATUS_LABELS[detail.deposit.status] }}
        </Badge>
        <span class="text-control text-muted-foreground tabular-nums">
          Dicetak: {{ printedDate }}
        </span>
      </div>
    </div>

    <dl class="grid gap-2 rounded-md border bg-muted/30 p-3 sm:grid-cols-3">
      <div>
        <dt class="text-xs text-muted-foreground">Tanggal Setor</dt>
        <dd class="text-control font-medium tabular-nums">
          {{ formatDate(detail.deposit.depositDate) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Jumlah Dokumen</dt>
        <dd class="text-control font-medium tabular-nums">
          {{ detail.deposit.items.length }} dokumen tunai
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Total Setoran Tunai</dt>
        <dd class="text-control font-semibold tabular-nums">
          {{ formatRupiah(detail.deposit.totalAmount) }}
        </dd>
      </div>
    </dl>

    <DepositSlipItemsTable
      :items="detail.deposit.items"
      :total-amount="detail.deposit.totalAmount"
    />

    <dl
      class="grid gap-2 rounded-md border bg-muted/20 p-3 sm:grid-cols-3"
      data-testid="deposit-slip-source-breakdown"
    >
      <div>
        <dt class="text-xs text-muted-foreground">Tagihan Santri</dt>
        <dd class="text-control font-semibold tabular-nums">
          {{ formatRupiah(sourceSubtotals.billPayment) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Tabungan Tunai</dt>
        <dd class="text-control font-semibold tabular-nums">
          {{ formatRupiah(sourceSubtotals.savingsDeposit) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Kas Masuk Lain</dt>
        <dd class="text-control font-semibold tabular-nums">
          {{ formatRupiah(sourceSubtotals.cashInflow) }}
        </dd>
      </div>
    </dl>

    <p
      v-if="detail.deposit.note"
      class="text-control text-muted-foreground"
    >
      Catatan: {{ detail.deposit.note }}
    </p>

    <div class="grid grid-cols-2 gap-6 pt-6 text-center text-control">
      <div class="space-y-14">
        <p class="font-medium">Yang Menyerahkan (Staf TU Keuangan)</p>
        <p class="border-t border-foreground pt-1">
          ({{ detail.deposit.submittedByName || '.'.repeat(42) }})
        </p>
      </div>
      <div class="space-y-14">
        <p class="font-medium">Yang Menerima (Bendahara)</p>
        <p class="border-t border-foreground pt-1">
          ({{ detail.deposit.receivedByName || '.'.repeat(42) }})
        </p>
      </div>
    </div>
  </div>
</template>
