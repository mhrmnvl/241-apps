<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import ReportPrintHeader from '../../reports/components/ReportPrintHeader.vue'
import { CATEGORY_DIRECTION_LABELS } from '../../shared/config'
import { formatPercent } from '../../shared/format'
import type {
  BudgetPlanItem,
  BudgetRealizationResponse,
} from '../../shared/types'
import BudgetPrintFooter from './BudgetPrintFooter.vue'

defineProps<{
  plan: BudgetPlanItem
  realization: BudgetRealizationResponse
  academicYearName: string
}>()
</script>

<template>
  <div
    class="print-only space-y-4"
    data-testid="budget-print-sheet"
  >
    <ReportPrintHeader
      title="Laporan Realisasi Anggaran RAPBM"
      :subtitle="`${plan.name} (${formatDate(plan.startDate)} - ${formatDate(plan.endDate)})`"
      :fund-label="`Tahun Ajaran ${academicYearName}`"
    />

    <div class="rounded-md border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead class="px-2">Arah</TableHead>
            <TableHead class="px-2">Pos Dana</TableHead>
            <TableHead class="px-2">Kategori</TableHead>
            <TableHead class="px-2 text-right">Pagu</TableHead>
            <TableHead class="px-2 text-right">Realisasi</TableHead>
            <TableHead class="px-2 text-right">Sisa</TableHead>
            <TableHead class="px-2 text-right">Serapan</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="line in realization.lines"
            :key="`print-${line.fundId}-${line.categoryId}`"
          >
            <TableCell class="px-2 py-1.5">
              {{ CATEGORY_DIRECTION_LABELS[line.direction] }}
            </TableCell>
            <TableCell class="px-2 py-1.5">
              {{ line.fundCode }} - {{ line.fundName }}
            </TableCell>
            <TableCell class="px-2 py-1.5">
              {{ line.categoryCode }} - {{ line.categoryName }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatRupiah(line.plannedAmount) }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatRupiah(line.realizedAmount) }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatRupiah(line.remainingAmount) }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatPercent(line.absorptionPercent) }}
            </TableCell>
          </TableRow>
          <TableRow
            v-for="line in realization.unbudgetedLines"
            :key="`print-unb-${line.fundId}-${line.categoryId}`"
          >
            <TableCell class="px-2 py-1.5">
              {{ CATEGORY_DIRECTION_LABELS[line.direction] }} (Non-Pagu)
            </TableCell>
            <TableCell class="px-2 py-1.5">
              {{ line.fundCode }} - {{ line.fundName }}
            </TableCell>
            <TableCell class="px-2 py-1.5">
              {{ line.categoryCode }} - {{ line.categoryName }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatRupiah(0) }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatRupiah(line.realizedAmount) }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">
              {{ formatRupiah(line.remainingAmount) }}
            </TableCell>
            <TableCell class="px-2 py-1.5 text-right tabular-nums">-</TableCell>
          </TableRow>
        </TableBody>
        <BudgetPrintFooter :totals="realization.totals" />
      </Table>
    </div>
  </div>
</template>
