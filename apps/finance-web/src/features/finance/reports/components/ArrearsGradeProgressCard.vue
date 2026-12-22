<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Download } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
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
import type {
  BillingProgressTotals,
  GradeBillingProgressRow,
} from '../utils/billingRecap'

defineProps<{
  rows: GradeBillingProgressRow[]
  totals: BillingProgressTotals
}>()

const emit = defineEmits<{
  export: []
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Progres Tagihan per Tingkat / Kelas</CardTitle>
      <Button
        type="button"
        variant="outline"
        size="sm"
        class="no-print shrink-0"
        data-testid="export-grade-progress-button"
        @click="emit('export')"
      >
        <Download aria-hidden="true" />
        Unduh Excel
      </Button>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table data-testid="grade-progress-table">
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-3">Tingkat / Kelas</TableHead>
              <TableHead class="px-3 text-right">Pembayar</TableHead>
              <TableHead class="px-3 text-right">Tagihan</TableHead>
              <TableHead class="px-3 text-right">Tanggungan</TableHead>
              <TableHead class="px-3 text-right">Terbayar</TableHead>
              <TableHead class="px-3 text-right">Kurang</TableHead>
              <TableHead class="px-3 text-right">Progres</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="(row, index) in rows"
              :key="row.groupName"
              :class="
                index % 2 === 0
                  ? 'bg-card hover:bg-table-stripe-hover'
                  : 'bg-table-stripe hover:bg-table-stripe-hover'
              "
            >
              <TableCell class="px-3 py-2 font-medium">
                {{ row.groupName }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right tabular-nums">
                {{ row.payerCount }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right tabular-nums">
                {{ row.billCount }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right tabular-nums">
                {{ formatRupiah(row.billed) }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right text-success tabular-nums">
                {{ formatRupiah(row.paid) }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right tabular-nums">
                {{ formatRupiah(row.remaining) }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right tabular-nums">
                <div class="inline-flex items-center gap-2">
                  <div class="h-2 w-20 overflow-hidden rounded-full bg-muted">
                    <div
                      class="h-full rounded-full bg-primary"
                      :style="{
                        width: `${Math.min(100, row.progressPercent)}%`,
                      }"
                    />
                  </div>
                  <span class="w-12 font-medium">
                    {{ row.progressPercent }}%
                  </span>
                </div>
              </TableCell>
            </TableRow>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell class="px-3 py-2 font-semibold">Total</TableCell>
              <TableCell
                class="px-3 py-2 text-right font-semibold tabular-nums"
              >
                {{ totals.payerCount }}
              </TableCell>
              <TableCell
                class="px-3 py-2 text-right font-semibold tabular-nums"
              >
                {{ totals.billCount }}
              </TableCell>
              <TableCell
                class="px-3 py-2 text-right font-semibold tabular-nums"
              >
                {{ formatRupiah(totals.billed) }}
              </TableCell>
              <TableCell
                class="px-3 py-2 text-right font-semibold text-success tabular-nums"
              >
                {{ formatRupiah(totals.paid) }}
              </TableCell>
              <TableCell
                class="px-3 py-2 text-right font-semibold tabular-nums"
              >
                {{ formatRupiah(totals.remaining) }}
              </TableCell>
              <TableCell
                class="px-3 py-2 text-right font-semibold tabular-nums"
              >
                {{ totals.progressPercent }}%
              </TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
