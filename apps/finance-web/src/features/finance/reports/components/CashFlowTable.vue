<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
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
import { CASH_FLOW_SOURCE_LABELS } from '../../shared/config'
import type { CashFlowItem, CashFlowReport } from '../../shared/types'

const props = defineProps<{
  report: CashFlowReport
}>()

interface SectionBlock {
  key: string
  title: string
  items: CashFlowItem[]
  subtotalLabel: string
  subtotal: number
}

const sections = computed<SectionBlock[]>(() => [
  {
    key: 'operating',
    title: 'Aktivitas Operasi',
    items: props.report.operatingItems,
    subtotalLabel: 'Arus Kas Bersih Aktivitas Operasi',
    subtotal: props.report.netOperating,
  },
  {
    key: 'adjustments',
    title: 'Penyesuaian & Mutasi Lainnya',
    items: props.report.adjustmentItems,
    subtotalLabel: 'Total Penyesuaian',
    subtotal: props.report.netAdjustments,
  },
  {
    key: 'investing',
    title: 'Aktivitas Investasi',
    items: props.report.investingItems,
    subtotalLabel: 'Arus Kas Bersih Aktivitas Investasi',
    subtotal: props.report.netInvesting,
  },
  {
    key: 'financing',
    title: 'Aktivitas Pendanaan',
    items: props.report.financingItems,
    subtotalLabel: 'Arus Kas Bersih Aktivitas Pendanaan',
    subtotal: props.report.netFinancing,
  },
])
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">
        Laporan Arus Kas: {{ formatDate(report.dateFrom) }} s.d.
        {{ formatDate(report.dateTo) }}
      </CardTitle>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-4">Kode</TableHead>
              <TableHead class="px-4">Pos Arus Kas</TableHead>
              <TableHead class="px-4 text-right">Jumlah</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <template
              v-for="section in sections"
              :key="section.key"
            >
              <TableRow class="bg-table-stripe hover:bg-table-stripe">
                <TableCell
                  colspan="3"
                  class="px-4 py-2 font-semibold"
                >
                  {{ section.title }}
                </TableCell>
              </TableRow>
              <TableRow v-if="section.items.length === 0">
                <TableCell
                  colspan="3"
                  class="px-4 py-2 text-control text-muted-foreground"
                >
                  Tidak ada mutasi pada bagian ini.
                </TableCell>
              </TableRow>
              <TableRow
                v-for="item in section.items"
                :key="`${section.key}-${item.code}`"
                class="bg-card hover:bg-table-stripe-hover"
              >
                <TableCell class="px-4 py-2 tabular-nums whitespace-nowrap">
                  {{ item.code }}
                </TableCell>
                <TableCell class="px-4 py-2">
                  {{
                    item.categoryName ??
                    CASH_FLOW_SOURCE_LABELS[item.sourceType]
                  }}
                </TableCell>
                <TableCell
                  class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
                >
                  {{ formatRupiah(item.amount) }}
                </TableCell>
              </TableRow>
              <TableRow class="bg-muted/30 font-medium hover:bg-muted/30">
                <TableCell
                  colspan="2"
                  class="px-4 py-2"
                >
                  {{ section.subtotalLabel }}
                </TableCell>
                <TableCell
                  class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
                >
                  {{ formatRupiah(section.subtotal) }}
                </TableCell>
              </TableRow>
            </template>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell
                colspan="2"
                class="px-4 py-2"
              >
                Kenaikan / (Penurunan) Kas Bersih
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.netCashChange) }}
              </TableCell>
            </TableRow>
            <TableRow>
              <TableCell
                colspan="2"
                class="px-4 py-2"
              >
                Saldo Kas Awal Periode
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.openingCash) }}
              </TableCell>
            </TableRow>
            <TableRow>
              <TableCell
                colspan="2"
                class="px-4 py-2 font-semibold"
              >
                Saldo Kas Akhir Periode
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
              >
                {{ formatRupiah(report.endingCash) }}
              </TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
