<script setup lang="ts">
import {
  formatMonthYear,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { BarChart3 } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { DashboardMonthlyPoint } from '../../shared/types'
import DashboardMonthlyFlowsChart from './DashboardMonthlyFlowsChart.vue'

const props = defineProps<{
  monthlySeries: DashboardMonthlyPoint[]
}>()

const maxFlow = computed(() =>
  Math.max(
    1,
    ...props.monthlySeries.map((item) => Math.max(item.inflow, item.outflow)),
  ),
)

function barWidth(amount: number): string {
  const ratio = Math.min(100, Math.round((amount / maxFlow.value) * 100))
  return `${ratio}%`
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Ringkasan Arus Kas Bulanan</CardTitle>
      <div class="flex items-center gap-4 text-xs text-muted-foreground">
        <span class="inline-flex items-center gap-1.5">
          <span
            aria-hidden="true"
            class="inline-block size-2.5 rounded-xs bg-success"
          />
          Pemasukan
        </span>
        <span class="inline-flex items-center gap-1.5">
          <span
            aria-hidden="true"
            class="inline-block size-2.5 rounded-xs bg-destructive"
          />
          Pengeluaran
        </span>
      </div>
    </CardHeader>
    <CardContent variant="flush">
      <p class="border-b px-4 py-2 text-control text-muted-foreground">
        Grafik dan rincian Pemasukan vs Pengeluaran (12 bulan terakhir)
      </p>
      <div
        v-if="monthlySeries.length === 0"
        class="p-4"
      >
        <Empty class="border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <BarChart3 aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>Belum ada arus kas bulanan</EmptyTitle>
            <EmptyDescription>
              Transaksi kas masuk dan kas keluar yang telah diposting akan
              muncul pada ringkasan ini.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      </div>

      <template v-else>
        <DashboardMonthlyFlowsChart :monthly-series="monthlySeries" />

        <div class="overflow-x-auto">
          <Table>
            <TableHeader>
              <TableRow class="bg-table-header hover:bg-table-header">
                <TableHead class="px-4">Bulan</TableHead>
                <TableHead class="px-4 text-right">Pemasukan</TableHead>
                <TableHead class="px-4 text-right">Pengeluaran</TableHead>
                <TableHead class="px-4 text-right">Selisih Bersih</TableHead>
                <TableHead class="hidden px-4 sm:table-cell">
                  Perbandingan
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              <TableRow
                v-for="(point, index) in monthlySeries"
                :key="point.month"
                :class="
                  index % 2 === 0
                    ? 'bg-card hover:bg-table-stripe-hover'
                    : 'bg-table-stripe hover:bg-table-stripe-hover'
                "
              >
                <TableCell class="px-4 py-2 font-medium text-foreground">
                  {{ formatMonthYear(point.year, point.monthNumber) }}
                </TableCell>
                <TableCell
                  class="px-4 py-2 text-right font-medium text-success tabular-nums"
                >
                  {{ formatRupiah(point.inflow) }}
                </TableCell>
                <TableCell
                  class="px-4 py-2 text-right font-medium text-destructive tabular-nums"
                >
                  {{ formatRupiah(point.outflow) }}
                </TableCell>
                <TableCell
                  class="px-4 py-2 text-right font-semibold tabular-nums"
                  :class="point.net >= 0 ? 'text-success' : 'text-destructive'"
                >
                  {{ formatRupiah(point.net) }}
                </TableCell>
                <TableCell class="hidden px-4 py-2 sm:table-cell">
                  <div
                    aria-hidden="true"
                    class="flex min-w-28 flex-col gap-1"
                  >
                    <div
                      class="h-1.5 w-full overflow-hidden rounded-full bg-muted"
                    >
                      <div
                        class="h-full rounded-full bg-success"
                        :style="{ width: barWidth(point.inflow) }"
                      />
                    </div>
                    <div
                      class="h-1.5 w-full overflow-hidden rounded-full bg-muted"
                    >
                      <div
                        class="h-full rounded-full bg-destructive"
                        :style="{ width: barWidth(point.outflow) }"
                      />
                    </div>
                  </div>
                </TableCell>
              </TableRow>
            </TableBody>
          </Table>
        </div>
      </template>
    </CardContent>
  </Card>
</template>
