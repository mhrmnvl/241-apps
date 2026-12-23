<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { AlertCircle, CheckCircle2 } from '@lucide/vue'

defineProps<{
  totalDebit: number
  totalCredit: number
  isBalanced: boolean
}>()
</script>

<template>
  <div
    class="flex flex-col gap-2 rounded-md border bg-muted/30 p-3 sm:flex-row sm:items-center sm:justify-between"
  >
    <div class="flex flex-wrap items-center gap-4 tabular-nums">
      <div>
        <span class="text-control text-muted-foreground">Total Debit: </span>
        <span class="font-semibold text-foreground">
          {{ formatRupiah(totalDebit) }}
        </span>
      </div>
      <div>
        <span class="text-control text-muted-foreground">Total Kredit: </span>
        <span class="font-semibold text-foreground">
          {{ formatRupiah(totalCredit) }}
        </span>
      </div>
      <div v-if="totalDebit !== totalCredit">
        <span class="text-control text-muted-foreground">Selisih: </span>
        <span class="font-semibold text-destructive">
          {{ formatRupiah(Math.abs(totalDebit - totalCredit)) }}
        </span>
      </div>
    </div>

    <div
      data-testid="balance-indicator"
      class="flex items-center gap-1.5 font-medium"
      :class="
        totalDebit === 0 && totalCredit === 0
          ? 'text-muted-foreground'
          : isBalanced
            ? 'text-success'
            : 'text-destructive'
      "
    >
      <component
        :is="isBalanced ? CheckCircle2 : AlertCircle"
        v-if="totalDebit > 0 || totalCredit > 0"
        class="size-4 shrink-0"
        aria-hidden="true"
      />
      <span>
        {{
          totalDebit === 0 && totalCredit === 0
            ? 'Belum ada nominal'
            : isBalanced
              ? 'Seimbang'
              : 'Belum Seimbang'
        }}
      </span>
    </div>
  </div>
</template>
