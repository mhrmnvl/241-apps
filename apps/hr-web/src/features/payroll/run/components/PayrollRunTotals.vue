<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import type { PayrollRun } from '../types'

defineProps<{ totals: PayrollRun['totals'] }>()
</script>

<template>
  <div class="grid gap-3 sm:grid-cols-4">
    <div class="rounded-lg border p-4">
      <p class="text-xs text-muted-foreground">Pegawai</p>
      <p class="text-lg font-semibold">
        {{ totals.employeeCount }}
      </p>
    </div>
    <div class="rounded-lg border p-4">
      <p class="text-xs text-muted-foreground">Bruto</p>
      <p class="text-lg font-semibold">
        {{ formatRupiah(totals.gross) }}
      </p>
    </div>
    <div class="rounded-lg border p-4">
      <p class="text-xs text-muted-foreground">Potongan</p>
      <p class="text-lg font-semibold">
        {{ formatRupiah(totals.deductions) }}
      </p>
    </div>
    <div class="rounded-lg border p-4">
      <p class="text-xs text-muted-foreground">Bersih</p>
      <p class="text-lg font-semibold">
        {{ formatRupiah(totals.net) }}
      </p>
    </div>
  </div>
</template>
