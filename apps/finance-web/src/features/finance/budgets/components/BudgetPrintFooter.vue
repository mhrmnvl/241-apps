<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { TableCell, TableFooter, TableRow } from '@mts241alikhlash/ui/table'
import { formatPercent } from '../../shared/format'
import type { BudgetRealizationResponse } from '../../shared/types'
import { computeBudgetTotalPercent } from '../schemas/budgetSchema'

defineProps<{
  totals: BudgetRealizationResponse['totals']
}>()
</script>

<template>
  <TableFooter>
    <TableRow>
      <TableCell
        colspan="3"
        class="px-2 py-1.5 font-semibold"
      >
        Total Pemasukan Dianggarkan
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedInflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.realizedInflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedInflow - totals.realizedInflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatPercent(totals.inflowRealizationPercent) }}
      </TableCell>
    </TableRow>
    <TableRow>
      <TableCell
        colspan="3"
        class="px-2 py-1.5 font-medium"
      >
        Pemasukan Non-Pagu
      </TableCell>
      <TableCell
        class="px-2 py-1.5 text-right text-muted-foreground tabular-nums"
      >
        -
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right tabular-nums">
        {{ formatRupiah(totals.unbudgetedInflow) }}
      </TableCell>
      <TableCell
        class="px-2 py-1.5 text-right text-muted-foreground tabular-nums"
      >
        -
      </TableCell>
      <TableCell
        class="px-2 py-1.5 text-right text-muted-foreground tabular-nums"
      >
        -
      </TableCell>
    </TableRow>
    <TableRow>
      <TableCell
        colspan="3"
        class="px-2 py-1.5 font-semibold"
      >
        Total Realisasi Pemasukan
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedInflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.totalInflowRealized) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedInflow - totals.totalInflowRealized) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{
          formatPercent(
            computeBudgetTotalPercent(
              totals.totalInflowRealized,
              totals.plannedInflow,
            ),
          )
        }}
      </TableCell>
    </TableRow>
    <TableRow>
      <TableCell
        colspan="3"
        class="px-2 py-1.5 font-semibold"
      >
        Total Pengeluaran Dianggarkan
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedOutflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.realizedOutflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedOutflow - totals.realizedOutflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatPercent(totals.outflowAbsorptionPercent) }}
      </TableCell>
    </TableRow>
    <TableRow>
      <TableCell
        colspan="3"
        class="px-2 py-1.5 font-medium"
      >
        Pengeluaran Non-Pagu
      </TableCell>
      <TableCell
        class="px-2 py-1.5 text-right text-muted-foreground tabular-nums"
      >
        -
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right tabular-nums">
        {{ formatRupiah(totals.unbudgetedOutflow) }}
      </TableCell>
      <TableCell
        class="px-2 py-1.5 text-right text-muted-foreground tabular-nums"
      >
        -
      </TableCell>
      <TableCell
        class="px-2 py-1.5 text-right text-muted-foreground tabular-nums"
      >
        -
      </TableCell>
    </TableRow>
    <TableRow>
      <TableCell
        colspan="3"
        class="px-2 py-1.5 font-semibold"
      >
        Total Realisasi Pengeluaran
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedOutflow) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.totalOutflowRealized) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{ formatRupiah(totals.plannedOutflow - totals.totalOutflowRealized) }}
      </TableCell>
      <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
        {{
          formatPercent(
            computeBudgetTotalPercent(
              totals.totalOutflowRealized,
              totals.plannedOutflow,
            ),
          )
        }}
      </TableCell>
    </TableRow>
  </TableFooter>
</template>
