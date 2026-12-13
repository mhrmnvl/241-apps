<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { BILL_STATUS_LABELS, BILL_STATUS_VARIANTS } from '../../shared/config'
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type { StudentBillsReport } from '../../shared/types'

defineProps<{
  bills: StudentBillsReport['bills']
}>()
</script>

<template>
  <div class="overflow-x-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow class="bg-table-header hover:bg-table-header">
          <TableHead class="px-3">No. Tagihan</TableHead>
          <TableHead class="px-3">Terbit</TableHead>
          <TableHead class="px-3">Jatuh Tempo</TableHead>
          <TableHead class="px-3 text-right">Total</TableHead>
          <TableHead class="px-3 text-right">Dibayar</TableHead>
          <TableHead class="px-3 text-right">Sisa</TableHead>
          <TableHead class="px-3 text-center">Status</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(entry, index) in bills"
          :key="entry.bill.id"
          :class="
            index % 2 === 0
              ? 'bg-card hover:bg-table-stripe-hover'
              : 'bg-table-stripe hover:bg-table-stripe-hover'
          "
        >
          <TableCell class="px-3 py-2 font-medium tabular-nums">
            {{ entry.bill.billNumber }}
          </TableCell>
          <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
            {{ formatAccountingDate(entry.bill.issueDate) }}
          </TableCell>
          <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
            {{ formatAccountingDate(entry.bill.dueDate) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ formatRupiah(entry.bill.totalAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ formatRupiah(entry.bill.paidAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(entry.remainingAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-center">
            <div class="flex flex-wrap items-center justify-center gap-1">
              <Badge :variant="BILL_STATUS_VARIANTS[entry.bill.status]">
                {{ BILL_STATUS_LABELS[entry.bill.status] }}
              </Badge>
              <Badge
                v-if="entry.isOverdue"
                variant="destructive"
              >
                Menunggak
              </Badge>
            </div>
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
