<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  ACCOUNT_TYPE_LABELS,
  JOURNAL_SOURCE_TYPE_LABELS,
  NORMAL_BALANCE_LABELS,
} from '../../shared/config'
import type { GeneralLedgerAccount } from '../../shared/types'

defineProps<{
  account: GeneralLedgerAccount
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">
        {{ account.accountCode }} - {{ account.accountName }}
      </CardTitle>
      <div class="flex flex-wrap items-center gap-2 text-control">
        <Badge variant="outline">
          {{ ACCOUNT_TYPE_LABELS[account.accountType] }}
        </Badge>
        <span class="text-muted-foreground">
          Normal: {{ NORMAL_BALANCE_LABELS[account.normalBalance] }}
        </span>
      </div>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-4">Tanggal</TableHead>
              <TableHead class="px-4">No. Bukti</TableHead>
              <TableHead class="px-4">Sumber</TableHead>
              <TableHead class="px-4">Pos</TableHead>
              <TableHead class="px-4">Uraian</TableHead>
              <TableHead class="px-4 text-right">Debit</TableHead>
              <TableHead class="px-4 text-right">Kredit</TableHead>
              <TableHead class="px-4 text-right">Saldo</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow class="bg-muted/30 hover:bg-muted/30">
              <TableCell
                colspan="7"
                class="px-4 py-2 font-medium"
              >
                Saldo Awal
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(account.openingBalance) }}
              </TableCell>
            </TableRow>

            <TableRow v-if="account.entries.length === 0">
              <TableCell
                colspan="8"
                class="px-4 py-3 text-center text-control text-muted-foreground"
              >
                Tidak ada mutasi selama periode ini.
              </TableCell>
            </TableRow>

            <TableRow
              v-for="(entry, index) in account.entries"
              :key="`${entry.journalEntryId}-${index}`"
              :class="
                index % 2 === 0
                  ? 'bg-card hover:bg-table-stripe-hover'
                  : 'bg-table-stripe hover:bg-table-stripe-hover'
              "
            >
              <TableCell class="px-4 py-2 tabular-nums whitespace-nowrap">
                {{ formatDate(entry.entryDate) }}
              </TableCell>
              <TableCell class="px-4 py-2 tabular-nums whitespace-nowrap">
                {{ entry.entryNumber }}
              </TableCell>
              <TableCell class="px-4 py-2 whitespace-nowrap">
                {{ JOURNAL_SOURCE_TYPE_LABELS[entry.sourceType] }}
              </TableCell>
              <TableCell class="px-4 py-2 whitespace-nowrap">
                {{ entry.fundName ?? '-' }}
              </TableCell>
              <TableCell class="px-4 py-2 whitespace-normal">
                {{ entry.description }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ entry.debit > 0 ? formatRupiah(entry.debit) : '-' }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ entry.credit > 0 ? formatRupiah(entry.credit) : '-' }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(entry.runningBalance) }}
              </TableCell>
            </TableRow>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell
                colspan="5"
                class="px-4 py-2 font-semibold"
              >
                Total Mutasi &amp; Saldo Akhir
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(account.totalDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(account.totalCredit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(account.endingBalance) }}
              </TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
