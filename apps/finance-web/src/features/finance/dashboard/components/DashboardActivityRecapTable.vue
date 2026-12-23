<script setup lang="ts">
import {
  formatNumber,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import {
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { DashboardClassActivityRecap } from '../../shared/types'
import { recapGroupLabel } from '../utils/recapGroupLabel'

defineProps<{
  rows: DashboardClassActivityRecap[]
  totals: {
    billed: number
    paid: number
    remaining: number
    progressPercent: number
  }
}>()

function formatRecapPercent(value: number): string {
  return `${formatNumber(value, 1)}%`
}
</script>

<template>
  <div class="overflow-x-auto">
    <Table>
      <TableHeader>
        <TableRow class="bg-table-header hover:bg-table-header">
          <TableHead class="px-4">Kelas</TableHead>
          <TableHead class="px-4">Kegiatan / Biaya</TableHead>
          <TableHead class="px-4 text-right">Santri</TableHead>
          <TableHead class="px-4 text-right">Tanggungan</TableHead>
          <TableHead class="px-4 text-right">Terbayar</TableHead>
          <TableHead class="px-4 text-right">Kurang</TableHead>
          <TableHead class="px-4 text-right">Progres</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(row, index) in rows"
          :key="`${recapGroupLabel(row)}-${row.feeTypeId}`"
          :class="
            index % 2 === 0
              ? 'bg-card hover:bg-table-stripe-hover'
              : 'bg-table-stripe hover:bg-table-stripe-hover'
          "
        >
          <TableCell class="px-4 py-2 font-medium text-foreground">
            {{ recapGroupLabel(row) }}
          </TableCell>
          <TableCell class="px-4 py-2 text-foreground">
            {{ row.feeTypeName }}
          </TableCell>
          <TableCell class="px-4 py-2 text-right tabular-nums">
            {{ row.payerCount }}
          </TableCell>
          <TableCell class="px-4 py-2 text-right tabular-nums">
            {{ formatRupiah(row.billedAmount) }}
          </TableCell>
          <TableCell
            class="px-4 py-2 text-right font-medium text-success tabular-nums"
          >
            {{ formatRupiah(row.paidAmount) }}
          </TableCell>
          <TableCell
            class="px-4 py-2 text-right font-medium tabular-nums"
            :class="
              row.remainingAmount > 0
                ? 'text-destructive'
                : 'text-muted-foreground'
            "
          >
            {{ formatRupiah(row.remainingAmount) }}
          </TableCell>
          <TableCell class="px-4 py-2 text-right tabular-nums">
            <div class="inline-flex min-w-28 items-center justify-end gap-2">
              <div
                aria-hidden="true"
                class="h-1.5 w-16 overflow-hidden rounded-full bg-muted"
              >
                <div
                  class="h-full rounded-full bg-primary"
                  :style="{
                    width: `${Math.min(100, Math.round(row.progressPercent))}%`,
                  }"
                />
              </div>
              <span class="w-11 font-medium">
                {{ formatRecapPercent(row.progressPercent) }}
              </span>
            </div>
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow>
          <TableCell
            colspan="3"
            class="px-4 py-2 font-semibold"
          >
            Total Rekap Terfilter
          </TableCell>
          <TableCell class="px-4 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(totals.billed) }}
          </TableCell>
          <TableCell
            class="px-4 py-2 text-right font-semibold text-success tabular-nums"
          >
            {{ formatRupiah(totals.paid) }}
          </TableCell>
          <TableCell
            class="px-4 py-2 text-right font-semibold text-destructive tabular-nums"
          >
            {{ formatRupiah(totals.remaining) }}
          </TableCell>
          <TableCell class="px-4 py-2 text-right font-semibold tabular-nums">
            {{ formatRecapPercent(totals.progressPercent) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
