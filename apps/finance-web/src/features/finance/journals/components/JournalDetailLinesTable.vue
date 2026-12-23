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
import type {
  AccountItem,
  FundItem,
  JournalEntryItem,
} from '../../shared/types'

defineProps<{
  lines: JournalEntryItem['lines']
  accountsById: ReadonlyMap<string, AccountItem>
  fundsById: ReadonlyMap<string, FundItem>
  totalDebit: number
  totalCredit: number
}>()
</script>

<template>
  <div class="overflow-x-auto rounded-md border bg-card">
    <Table>
      <TableHeader>
        <TableRow class="bg-table-header hover:bg-table-header">
          <TableHead>Akun COA</TableHead>
          <TableHead>Pos Dana</TableHead>
          <TableHead>Catatan</TableHead>
          <TableHead class="text-right">Debit</TableHead>
          <TableHead class="text-right">Kredit</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(line, idx) in lines"
          :key="line.id"
          :class="idx % 2 === 0 ? 'bg-card' : 'bg-table-stripe'"
        >
          <TableCell>
            {{
              accountsById.get(line.accountId)
                ? `${accountsById.get(line.accountId)!.code} - ${accountsById.get(line.accountId)!.name}`
                : line.accountId
            }}
          </TableCell>
          <TableCell>
            {{
              line.fundId
                ? (fundsById.get(line.fundId)?.name ?? line.fundId)
                : '-'
            }}
          </TableCell>
          <TableCell>{{ line.memo || '-' }}</TableCell>
          <TableCell class="text-right tabular-nums">
            {{ formatRupiah(line.debit) }}
          </TableCell>
          <TableCell class="text-right tabular-nums">
            {{ formatRupiah(line.credit) }}
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow class="bg-table-header font-semibold tabular-nums">
          <TableCell colspan="3">Total</TableCell>
          <TableCell class="text-right">
            {{ formatRupiah(totalDebit) }}
          </TableCell>
          <TableCell class="text-right">
            {{ formatRupiah(totalCredit) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
