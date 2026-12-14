<script setup lang="ts">
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type { CashbookReport } from '../../shared/types'

defineProps<{
  report: CashbookReport
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Periode</dt>
      <dd class="font-medium tabular-nums">
        {{ formatAccountingDate(report.fromDate) }} s.d.
        {{ formatAccountingDate(report.toDate) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Saldo Awal</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(report.openingBalance) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Debit</dt>
      <dd class="font-semibold text-success tabular-nums">
        {{ formatRupiah(report.totalDebit) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Kredit</dt>
      <dd class="font-semibold text-destructive tabular-nums">
        {{ formatRupiah(report.totalCredit) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Saldo Akhir</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(report.endingBalance) }}
      </dd>
    </div>
  </dl>
</template>
