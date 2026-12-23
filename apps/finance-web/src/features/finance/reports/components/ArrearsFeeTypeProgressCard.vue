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
import type { FeeTypeBillingProgressRow } from '../utils/billingRecap'

defineProps<{
  rows: FeeTypeBillingProgressRow[]
  totals: {
    itemCount: number
    billed: number
    paid: number
    remaining: number
    progressPercent: number
  }
}>()

const emit = defineEmits<{
  export: []
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Progres Tagihan per Jenis Biaya</CardTitle>
      <Button
        type="button"
        variant="outline"
        size="sm"
        class="no-print shrink-0"
        data-testid="export-feetype-progress-button"
        @click="emit('export')"
      >
        <Download aria-hidden="true" />
        Unduh Excel
      </Button>
    </CardHeader>
    <CardContent variant="flush">
      <div class="overflow-x-auto">
        <Table data-testid="feetype-progress-table">
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-3">Jenis Biaya</TableHead>
              <TableHead class="px-3 text-right">Item</TableHead>
              <TableHead class="px-3 text-right">Tanggungan</TableHead>
              <TableHead class="px-3 text-right">Terbayar</TableHead>
              <TableHead class="px-3 text-right">Kurang</TableHead>
              <TableHead class="px-3 text-right">Progres</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="(row, index) in rows"
              :key="row.feeTypeId"
              :class="
                index % 2 === 0
                  ? 'bg-card hover:bg-table-stripe-hover'
                  : 'bg-table-stripe hover:bg-table-stripe-hover'
              "
            >
              <TableCell class="px-3 py-2 font-medium">
                {{ row.label }}
              </TableCell>
              <TableCell class="px-3 py-2 text-right tabular-nums">
                {{ row.itemCount }}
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
                {{ totals.itemCount }}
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
