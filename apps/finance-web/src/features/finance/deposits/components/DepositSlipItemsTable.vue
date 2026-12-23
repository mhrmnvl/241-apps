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
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  CASHIER_DEPOSIT_SOURCE_SHORT_LABELS,
  CASHIER_DEPOSIT_SOURCE_VARIANTS,
} from '../../shared/config'
import type { CashierDepositLineItem } from '../../shared/types'
import { receiptDescription } from '../utils/receiptDescription'

defineProps<{
  items: CashierDepositLineItem[]
  totalAmount: number
}>()
</script>

<template>
  <div class="rounded-md border">
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="px-3">No.</TableHead>
          <TableHead class="px-3">Sumber</TableHead>
          <TableHead class="px-3">No. Dokumen</TableHead>
          <TableHead class="px-3">Tanggal</TableHead>
          <TableHead class="px-3">Pembayar / Keterangan</TableHead>
          <TableHead class="px-3 text-right">Nominal</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(item, index) in items"
          :key="item.id"
        >
          <TableCell class="px-3 py-1.5 tabular-nums">
            {{ index + 1 }}
          </TableCell>
          <TableCell class="px-3 py-1.5 whitespace-nowrap">
            <Badge :variant="CASHIER_DEPOSIT_SOURCE_VARIANTS[item.sourceType]">
              {{ CASHIER_DEPOSIT_SOURCE_SHORT_LABELS[item.sourceType] }}
            </Badge>
          </TableCell>
          <TableCell
            class="px-3 py-1.5 font-medium tabular-nums whitespace-nowrap"
          >
            {{ item.documentNumber }}
            <Badge
              v-if="item.sourceStatus === 'VOIDED'"
              variant="destructive"
              class="ml-1"
            >
              Dibatalkan
            </Badge>
          </TableCell>
          <TableCell class="px-3 py-1.5 tabular-nums whitespace-nowrap">
            {{ formatDate(item.transactionDate) }}
          </TableCell>
          <TableCell class="px-3 py-1.5">
            <div>
              {{ item.counterpartyName || receiptDescription(item) }}
              <span
                v-if="item.counterpartyCode"
                class="text-xs text-muted-foreground tabular-nums"
              >
                ({{ item.counterpartyCode }})
              </span>
            </div>
            <p
              v-if="item.counterpartyName"
              class="text-xs text-muted-foreground"
            >
              {{ receiptDescription(item) }}
            </p>
          </TableCell>
          <TableCell class="px-3 py-1.5 text-right font-medium tabular-nums">
            {{ formatRupiah(item.amount) }}
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow>
          <TableCell
            colspan="5"
            class="px-3 py-1.5 font-semibold"
          >
            Total Uang Tunai Diserahkan
          </TableCell>
          <TableCell class="px-3 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(totalAmount) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
