<script setup lang="ts">
import {
  formatDate,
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
import { JOURNAL_SOURCE_TYPE_LABELS } from '../../shared/config'
import type { CashbookEntry, CashbookReport } from '../../shared/types'

defineProps<{
  report: CashbookReport
  entries: CashbookEntry[]
}>()
</script>

<template>
  <div class="print-only rounded-md border">
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="px-2">No. Bukti</TableHead>
          <TableHead class="px-2">Tanggal</TableHead>
          <TableHead class="px-2">Akun Kas</TableHead>
          <TableHead class="px-2">Pos Dana</TableHead>
          <TableHead class="px-2">Kategori</TableHead>
          <TableHead class="px-2">Uraian</TableHead>
          <TableHead class="px-2 text-right">Debit</TableHead>
          <TableHead class="px-2 text-right">Kredit</TableHead>
          <TableHead class="px-2 text-right">Saldo</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow>
          <TableCell
            colspan="8"
            class="px-2 py-1.5 font-medium"
          >
            Saldo Awal
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.openingBalance) }}
          </TableCell>
        </TableRow>
        <TableRow
          v-for="(entry, index) in entries"
          :key="`${entry.journalEntryId}-${index}`"
        >
          <TableCell class="px-2 py-1.5 tabular-nums whitespace-nowrap">
            {{ entry.entryNumber }}
          </TableCell>
          <TableCell class="px-2 py-1.5 tabular-nums whitespace-nowrap">
            {{ formatDate(entry.entryDate) }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{ entry.cashAccountName }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{ entry.fundName ?? '-' }}
          </TableCell>
          <TableCell class="px-2 py-1.5">
            {{
              entry.categoryName ?? JOURNAL_SOURCE_TYPE_LABELS[entry.sourceType]
            }}
          </TableCell>
          <TableCell class="px-2 py-1.5 whitespace-normal">
            {{ entry.description }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ entry.debit > 0 ? formatRupiah(entry.debit) : '-' }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right tabular-nums">
            {{ entry.credit > 0 ? formatRupiah(entry.credit) : '-' }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-medium tabular-nums">
            {{ formatRupiah(entry.runningBalance) }}
          </TableCell>
        </TableRow>
      </TableBody>
      <TableFooter>
        <TableRow>
          <TableCell
            colspan="6"
            class="px-2 py-1.5 font-semibold"
          >
            Total Mutasi &amp; Saldo Akhir
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totalDebit) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.totalCredit) }}
          </TableCell>
          <TableCell class="px-2 py-1.5 text-right font-semibold tabular-nums">
            {{ formatRupiah(report.endingBalance) }}
          </TableCell>
        </TableRow>
      </TableFooter>
    </Table>
  </div>
</template>
