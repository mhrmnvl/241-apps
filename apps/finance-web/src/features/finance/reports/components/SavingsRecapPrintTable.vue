<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import {
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { SavingsRecapItem, SavingsRecapReport } from '../../shared/types'

defineProps<{
  report: SavingsRecapReport
  items: SavingsRecapItem[]
}>()
</script>

<template>
  <div
    class="print-only rounded-md border"
    data-testid="savings-recap-print-table"
  >
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="px-2">NIS</TableHead>
          <TableHead class="px-2">Nama Santri</TableHead>
          <TableHead class="px-2">Kelas</TableHead>
          <TableHead class="px-2">Status</TableHead>
          <TableHead class="px-2 text-right">Total Setoran</TableHead>
          <TableHead class="px-2 text-right">Total Penarikan</TableHead>
          <TableHead class="px-2 text-right">Saldo Akhir</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(item, index) in items"
          :key="`${item.accountId}-${index}`"
        >
          <TableCell class="px-2 py-1.5 tabular-nums">
            {{ item.nis ?? '-' }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{ item.studentName ?? item.userId }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{ item.gradeName ?? '-' }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{ item.isActive ? 'Aktif' : 'Nonaktif' }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ formatRupiah(item.totalDeposits) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ formatRupiah(item.totalWithdrawals) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-medium tabular-nums">
            {{ formatRupiah(item.currentBalance) }}
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow>
          <TableCell
            colspan="4"
            class="px-2 py-1.5 font-semibold"
          >
            Total Kewajiban Tabungan Santri
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totals.totalDeposits) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totals.totalWithdrawals) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totals.totalSavingsLiability) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
