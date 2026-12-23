<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import { RESTRICTION_LABELS } from '../../shared/config'
import type { FundCashbookReport } from '../../shared/types'

defineProps<{
  report: FundCashbookReport
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Pos Dana</dt>
      <dd class="flex flex-wrap items-center gap-2 font-medium">
        <span>
          {{
            report.fund
              ? `${report.fund.code} - ${report.fund.name}`
              : 'Semua Pos Dana'
          }}
        </span>
        <Badge
          v-if="report.fund"
          :variant="
            report.fund.restriction === 'RESTRICTED' ? 'warning' : 'info'
          "
        >
          {{ RESTRICTION_LABELS[report.fund.restriction] }}
        </Badge>
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Saldo Awal Pos</dt>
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
      <dt class="text-control text-muted-foreground">Saldo Akhir Pos</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(report.endingBalance) }}
      </dd>
    </div>
  </dl>
</template>
