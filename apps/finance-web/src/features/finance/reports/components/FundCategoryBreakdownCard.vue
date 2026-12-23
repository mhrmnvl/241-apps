<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Tags } from '@lucide/vue'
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
import {
  CATEGORY_DIRECTION_LABELS,
  CATEGORY_SCOPE_LABELS,
} from '../../shared/config'
import type { FundCashbookCategoryBreakdown } from '../../shared/types'

defineProps<{
  categoryBreakdown: FundCashbookCategoryBreakdown[]
}>()
</script>

<template>
  <Card
    gap="none"
    data-testid="fund-category-breakdown-card"
    :class="categoryBreakdown.length === 0 ? 'no-print' : undefined"
  >
    <CardHeader standard>
      <CardTitle size="md">Ringkasan per Kategori</CardTitle>
    </CardHeader>
    <CardContent variant="flush">
      <div
        v-if="categoryBreakdown.length === 0"
        class="p-4"
      >
        <Empty class="border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Tags aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>Belum ada ringkasan kategori</EmptyTitle>
            <EmptyDescription>
              Mutasi per pos pada periode yang dipilih akan dikelompokkan di
              sini.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      </div>
      <div
        v-else
        class="overflow-x-auto"
      >
        <Table>
          <TableHeader>
            <TableRow class="bg-table-header hover:bg-table-header">
              <TableHead class="px-4">Kategori</TableHead>
              <TableHead class="px-4">Arah</TableHead>
              <TableHead class="px-4">Cakupan</TableHead>
              <TableHead class="px-4 text-right">Masuk (Debit)</TableHead>
              <TableHead class="px-4 text-right">Keluar (Kredit)</TableHead>
              <TableHead class="px-4 text-right">Neto</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="(item, index) in categoryBreakdown"
              :key="item.categoryId ?? 'uncategorized'"
              :class="
                index % 2 === 0
                  ? 'bg-card hover:bg-table-stripe-hover'
                  : 'bg-table-stripe hover:bg-table-stripe-hover'
              "
            >
              <TableCell class="px-4 py-2 font-medium">
                {{
                  item.categoryName ??
                  'Mutasi Tanpa Kategori (Transfer / Saldo Awal)'
                }}
              </TableCell>
              <TableCell class="px-4 py-2">
                {{
                  item.direction
                    ? CATEGORY_DIRECTION_LABELS[item.direction]
                    : '-'
                }}
              </TableCell>
              <TableCell class="px-4 py-2">
                {{ item.scope ? CATEGORY_SCOPE_LABELS[item.scope] : '-' }}
              </TableCell>
              <TableCell class="px-4 py-2 text-right tabular-nums">
                {{ formatRupiah(item.debit) }}
              </TableCell>
              <TableCell class="px-4 py-2 text-right tabular-nums">
                {{ formatRupiah(item.credit) }}
              </TableCell>
              <TableCell
                class="px-4 py-2 text-right font-semibold tabular-nums"
                :class="item.net >= 0 ? 'text-success' : 'text-destructive'"
              >
                {{ formatRupiah(item.net) }}
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
