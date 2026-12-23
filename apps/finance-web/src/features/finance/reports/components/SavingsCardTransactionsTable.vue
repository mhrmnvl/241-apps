<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  SAVINGS_TX_STATUS_LABELS,
  SAVINGS_TX_STATUS_VARIANTS,
  SAVINGS_TX_TYPE_LABELS,
  SAVINGS_TX_TYPE_VARIANTS,
} from '../../shared/config'
import type { SavingsCardReport } from '../../shared/types'

defineProps<{
  transactions: SavingsCardReport['transactions']
}>()
</script>

<template>
  <div class="overflow-x-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow class="bg-table-header hover:bg-table-header">
          <TableHead class="px-3">No. Slip</TableHead>
          <TableHead class="px-3">Tanggal</TableHead>
          <TableHead class="px-3 text-center">Jenis</TableHead>
          <TableHead class="px-3 text-right">Nominal</TableHead>
          <TableHead class="px-3 text-right">Saldo</TableHead>
          <TableHead class="px-3 text-center">Status</TableHead>
          <TableHead class="px-3">Keterangan</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(tx, index) in transactions"
          :key="tx.id"
          :class="
            index % 2 === 0
              ? 'bg-card hover:bg-table-stripe-hover'
              : 'bg-table-stripe hover:bg-table-stripe-hover'
          "
        >
          <TableCell class="px-3 py-2 font-medium tabular-nums">
            {{ tx.slipNumber }}
          </TableCell>
          <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
            {{ formatDate(tx.transactionDate) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-center">
            <Badge :variant="SAVINGS_TX_TYPE_VARIANTS[tx.type]">
              {{ SAVINGS_TX_TYPE_LABELS[tx.type] }}
            </Badge>
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ formatRupiah(tx.amount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(tx.balanceAfter) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-center">
            <Badge :variant="SAVINGS_TX_STATUS_VARIANTS[tx.status]">
              {{ SAVINGS_TX_STATUS_LABELS[tx.status] }}
            </Badge>
          </TableCell>
          <TableCell class="px-3 py-2">
            {{ tx.note ?? '-' }}
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
