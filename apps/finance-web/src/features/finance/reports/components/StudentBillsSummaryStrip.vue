<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { PAYER_KIND_LABELS } from '../../shared/config'
import type { StudentBillsReport } from '../../shared/types'

defineProps<{
  detail: StudentBillsReport
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Pembayar</dt>
      <dd class="font-medium">
        {{ detail.payerInfo.name }} ({{ detail.payerInfo.payerCode }}) ·
        {{ PAYER_KIND_LABELS[detail.payerInfo.payerKind] }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Tagihan</dt>
      <dd class="font-medium tabular-nums">
        {{ formatRupiah(detail.summary.totalBilled) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Dibayar</dt>
      <dd class="font-medium text-success tabular-nums">
        {{ formatRupiah(detail.summary.totalPaid) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Cicilan Berjalan</dt>
      <dd class="font-medium tabular-nums">
        {{ formatRupiah(detail.summary.runningInstallmentRemaining) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Menunggak</dt>
      <dd
        class="font-semibold tabular-nums"
        :class="
          detail.summary.overdueAmount > 0
            ? 'text-destructive'
            : 'text-foreground'
        "
      >
        {{ formatRupiah(detail.summary.overdueAmount) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Sisa</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(detail.summary.totalRemaining) }}
      </dd>
    </div>
  </dl>
</template>
