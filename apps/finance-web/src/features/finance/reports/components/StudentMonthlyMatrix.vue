<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import type { MonthlyMatrixCell } from '../utils/billingRecap'

defineProps<{
  months: MonthlyMatrixCell[]
}>()
</script>

<template>
  <div
    class="space-y-2"
    data-testid="student-monthly-matrix"
  >
    <p class="font-medium text-foreground">
      Kartu Pembayaran Bulanan (Juli – Juni)
    </p>
    <div class="grid grid-cols-3 gap-2 sm:grid-cols-6">
      <div
        v-for="cell in months"
        :key="cell.month"
        class="rounded-md border px-2 py-1.5 text-center"
        :class="
          cell.status === 'PAID'
            ? 'border-success/40 bg-success-soft'
            : cell.status === 'PARTIAL'
              ? 'border-warning/40 bg-warning-soft'
              : cell.status === 'OPEN'
                ? 'border-destructive/40 bg-destructive-soft'
                : 'bg-muted/20'
        "
      >
        <p class="text-xs font-medium text-foreground">
          {{ cell.monthLabel.slice(0, 3) }}
        </p>
        <p class="text-xs text-muted-foreground tabular-nums">
          {{
            cell.status === 'NONE'
              ? '-'
              : cell.status === 'PAID'
                ? 'Lunas'
                : formatRupiah(cell.remaining)
          }}
        </p>
      </div>
    </div>
  </div>
</template>
