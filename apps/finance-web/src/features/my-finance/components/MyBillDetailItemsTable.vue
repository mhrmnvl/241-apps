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
import type { StudentBillItem } from '@/features/finance/shared/types'

defineProps<{
  bill: StudentBillItem
  activeItems: StudentBillItem['items']
}>()
</script>

<template>
  <div class="overflow-x-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow class="bg-table-header hover:bg-table-header">
          <TableHead class="px-3">Komponen Biaya</TableHead>
          <TableHead class="px-3 text-right">Nominal</TableHead>
          <TableHead class="px-3 text-right">Potongan</TableHead>
          <TableHead class="px-3 text-right">Dibayar</TableHead>
          <TableHead class="px-3 text-right">Sisa</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow v-if="activeItems.length === 0">
          <TableCell
            colspan="5"
            class="px-3 py-4 text-center text-control text-muted-foreground"
          >
            Tidak ada komponen biaya aktif pada tagihan ini.
          </TableCell>
        </TableRow>
        <TableRow
          v-for="(item, index) in activeItems"
          :key="item.id"
          :class="
            index % 2 === 0
              ? 'bg-card hover:bg-table-stripe-hover'
              : 'bg-table-stripe hover:bg-table-stripe-hover'
          "
        >
          <TableCell class="px-3 py-2 font-medium">
            {{ item.description }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ formatRupiah(item.amount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ formatRupiah(item.waivedAmount + item.writtenOffAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ formatRupiah(item.paidAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(item.remainingAmount) }}
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow>
          <TableCell class="px-3 py-2 font-semibold">Total</TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(bill.totalAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(bill.waivedAmount + bill.writtenOffAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(bill.paidAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right font-semibold tabular-nums">
            {{ formatRupiah(bill.remainingAmount) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
