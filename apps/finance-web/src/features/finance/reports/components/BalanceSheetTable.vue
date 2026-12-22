<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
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
import type { BalanceSheetReport } from '../../shared/types'
import Isak35SectionRows from './Isak35SectionRows.vue'

defineProps<{
  report: BalanceSheetReport
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">
        Laporan Posisi Keuangan (Neraca) per
        {{ formatDate(report.asOfDate) }}
      </CardTitle>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-4">Kode</TableHead>
              <TableHead class="px-4">Pos Posisi Keuangan</TableHead>
              <TableHead class="px-4 text-right">Tanpa Pembatasan</TableHead>
              <TableHead class="px-4 text-right">Dengan Pembatasan</TableHead>
              <TableHead class="px-4 text-right">Total</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Isak35SectionRows
              title="Aset"
              :items="report.assetItems"
              total-label="Total Aset"
              :total="report.totals.assets"
              empty-label="Tidak ada saldo aset."
            />

            <Isak35SectionRows
              title="Liabilitas"
              :items="report.liabilityItems"
              total-label="Total Liabilitas"
              :total="report.totals.liabilities"
              empty-label="Tidak ada saldo liabilitas."
            />

            <Isak35SectionRows
              title="Aset Neto"
              :items="report.netAssetItems"
              total-label="Total Aset Neto"
              :total="report.totals.netAssets"
              empty-label="Tidak ada saldo aset neto tercatat."
            />

            <TableRow class="bg-card hover:bg-table-stripe-hover">
              <TableCell
                colspan="2"
                class="px-4 py-2 text-control text-muted-foreground"
              >
                Termasuk Surplus / (Defisit) Berjalan
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right text-control text-muted-foreground tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.accumulatedSurplus.unrestricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right text-control text-muted-foreground tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.accumulatedSurplus.restricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right text-control text-muted-foreground tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.accumulatedSurplus.total) }}
              </TableCell>
            </TableRow>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell
                colspan="2"
                class="px-4 py-2 font-semibold"
              >
                Total Liabilitas dan Aset Neto
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{
                  formatRupiah(
                    report.totals.liabilitiesAndNetAssets.unrestricted,
                  )
                }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{
                  formatRupiah(report.totals.liabilitiesAndNetAssets.restricted)
                }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.totals.liabilitiesAndNetAssets.total) }}
              </TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
