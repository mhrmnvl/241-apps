<script setup lang="ts">
import { computed } from 'vue'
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
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type { ActivityReport, TriColumnAmount } from '../../shared/types'
import Isak35SectionRows from './Isak35SectionRows.vue'

const props = defineProps<{
  report: ActivityReport
}>()

const summaryRows = computed<
  {
    key: string
    label: string
    amount: TriColumnAmount
    rowClass: string
  }[]
>(() => [
  {
    key: 'surplus',
    label: 'Surplus / (Defisit) Periode Berjalan',
    amount: props.report.surplusDeficit,
    rowClass: 'bg-card font-semibold hover:bg-table-stripe-hover',
  },
  {
    key: 'reclass',
    label: 'Reklasifikasi Aset Neto Antar Pembatasan',
    amount: props.report.netAssetReclassification,
    rowClass: 'bg-table-stripe hover:bg-table-stripe-hover',
  },
  {
    key: 'other',
    label: 'Perubahan Aset Neto Lainnya',
    amount: props.report.netAssetOtherChanges,
    rowClass: 'bg-card hover:bg-table-stripe-hover',
  },
  {
    key: 'change',
    label: 'Kenaikan / (Penurunan) Aset Neto',
    amount: props.report.changeInNetAssets,
    rowClass: 'bg-table-stripe font-medium hover:bg-table-stripe-hover',
  },
  {
    key: 'beginning',
    label: 'Aset Neto Awal Periode',
    amount: props.report.beginningNetAssets,
    rowClass: 'bg-card hover:bg-table-stripe-hover',
  },
])
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">
        Laporan Aktivitas (ISAK 35):
        {{ formatAccountingDate(report.fromDate) }} s.d.
        {{ formatAccountingDate(report.toDate) }}
      </CardTitle>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-4">Kode</TableHead>
              <TableHead class="px-4">Uraian Akun</TableHead>
              <TableHead class="px-4 text-right">Tanpa Pembatasan</TableHead>
              <TableHead class="px-4 text-right">Dengan Pembatasan</TableHead>
              <TableHead class="px-4 text-right">Total</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Isak35SectionRows
              title="Pendapatan"
              :items="report.revenues"
              total-label="Jumlah Pendapatan"
              :total="report.totalRevenue"
              empty-label="Tidak ada pendapatan pada periode ini."
            />

            <Isak35SectionRows
              v-if="report.contraRevenues.length > 0"
              title="Potongan & Keringanan"
              :items="report.contraRevenues"
              total-label="Jumlah Potongan & Keringanan"
              :total="report.totalContraRevenue"
              negate
            />

            <TableRow class="bg-muted/30 font-semibold hover:bg-muted/30">
              <TableCell
                colspan="2"
                class="px-4 py-2"
              >
                Pendapatan Bersih
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.netRevenue.unrestricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.netRevenue.restricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.netRevenue.total) }}
              </TableCell>
            </TableRow>

            <Isak35SectionRows
              title="Beban"
              :items="report.expenses"
              total-label="Jumlah Beban"
              :total="report.totalExpense"
              empty-label="Tidak ada beban pada periode ini."
            />

            <TableRow
              v-for="row in summaryRows"
              :key="row.key"
              :class="row.rowClass"
            >
              <TableCell
                colspan="2"
                class="px-4 py-2"
              >
                {{ row.label }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.amount.unrestricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.amount.restricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(row.amount.total) }}
              </TableCell>
            </TableRow>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell
                colspan="2"
                class="px-4 py-2 font-semibold"
              >
                Aset Neto Akhir Periode
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.endingNetAssets.unrestricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.endingNetAssets.restricted) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.endingNetAssets.total) }}
              </TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
