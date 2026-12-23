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
import { PAYER_KIND_LABELS } from '../../shared/config'
import type { ArrearsPayerItem, ArrearsReport } from '../../shared/types'

defineProps<{
  report: ArrearsReport
  items: ArrearsPayerItem[]
}>()
</script>

<template>
  <div
    class="print-only rounded-md border"
    data-testid="arrears-print-table"
  >
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="px-2">Nama Pembayar</TableHead>
          <TableHead class="px-2">Kode</TableHead>
          <TableHead class="px-2">Kategori</TableHead>
          <TableHead class="px-2 text-right">Tagihan</TableHead>
          <TableHead class="px-2 text-right">Cicilan Berjalan</TableHead>
          <TableHead class="px-2 text-right">Menunggak</TableHead>
          <TableHead class="px-2 text-right">Total Sisa</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(item, index) in items"
          :key="`${item.payerUserId}-${index}`"
        >
          <TableCell class="px-2 py-1.5">{{ item.payerName }}</TableCell>
          <TableCell class="px-2 py-1.5 tabular-nums">
            {{ item.payerCode }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{ PAYER_KIND_LABELS[item.payerKind] }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ item.openBillCount }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ formatRupiah(item.runningInstallmentRemaining) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ formatRupiah(item.overdueAmount) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-medium tabular-nums">
            {{ formatRupiah(item.totalRemaining) }}
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow>
          <TableCell
            colspan="3"
            class="px-2 py-1.5 font-semibold"
          >
            Total Piutang Terbuka
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ report.totals.openBillCount }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totals.runningInstallmentRemaining) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totals.overdueAmount) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totals.totalRemaining) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
