<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { AlertTriangle, CheckCircle2 } from '@lucide/vue'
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
import { ACCOUNT_TYPE_LABELS } from '../../shared/config'
import type { TrialBalanceReport } from '../../shared/types'

defineProps<{
  report: TrialBalanceReport
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">
        Neraca Saldo per {{ formatDate(report.asOfDate) }}
      </CardTitle>
      <Badge
        :variant="report.isBalanced ? 'success' : 'destructive'"
        data-testid="trial-balance-status-badge"
      >
        <CheckCircle2
          v-if="report.isBalanced"
          aria-hidden="true"
        />
        <AlertTriangle
          v-else
          aria-hidden="true"
        />
        {{
          report.isBalanced
            ? 'Total Debit = Total Kredit (Seimbang)'
            : 'Tidak Seimbang'
        }}
      </Badge>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-4">Kode</TableHead>
              <TableHead class="px-4">Nama Akun</TableHead>
              <TableHead class="px-4">Tipe</TableHead>
              <TableHead class="px-4 text-right">Awal Debit</TableHead>
              <TableHead class="px-4 text-right">Awal Kredit</TableHead>
              <TableHead class="px-4 text-right">Mutasi Debit</TableHead>
              <TableHead class="px-4 text-right">Mutasi Kredit</TableHead>
              <TableHead class="px-4 text-right">Akhir Debit</TableHead>
              <TableHead class="px-4 text-right">Akhir Kredit</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="(row, index) in report.rows"
              :key="row.accountId"
              :class="
                index % 2 === 0
                  ? 'bg-card hover:bg-table-stripe-hover'
                  : 'bg-table-stripe hover:bg-table-stripe-hover'
              "
            >
              <TableCell class="px-4 py-2 tabular-nums whitespace-nowrap">
                {{ row.accountCode }}
              </TableCell>
              <TableCell class="px-4 py-2">
                {{ row.accountName }}
              </TableCell>
              <TableCell class="px-4 py-2 whitespace-nowrap">
                {{ ACCOUNT_TYPE_LABELS[row.accountType] }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.openingDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.openingCredit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.periodDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.periodCredit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-medium tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.endingDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-medium tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.endingCredit) }}
              </TableCell>
            </TableRow>
          </TableBody>
          <TableFooter data-testid="trial-balance-footer">
            <TableRow>
              <TableCell
                colspan="3"
                class="px-4 py-2 font-semibold"
              >
                Total Keseluruhan ({{
                  report.totalDebit === report.totalCredit
                    ? 'Seimbang'
                    : 'Selisih'
                }})
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totalOpeningDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totalOpeningCredit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totalPeriodDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totalPeriodCredit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totalDebit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totalCredit) }}
              </TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
