<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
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
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { formatPercent } from '../../shared/format'
import type { BudgetRealizationResponse } from '../../shared/types'

type RealizationLine = BudgetRealizationResponse['lines'][number]

defineProps<{
  direction: 'INFLOW' | 'OUTFLOW'
  lines: RealizationLine[]
}>()
</script>

<template>
  <Card
    gap="none"
    :data-testid="
      direction === 'INFLOW'
        ? 'budget-inflow-section'
        : 'budget-outflow-section'
    "
  >
    <CardHeader standard>
      <CardTitle size="md">
        {{
          direction === 'INFLOW'
            ? 'Target & Realisasi Pemasukan'
            : 'Pagu & Realisasi Pengeluaran'
        }}
      </CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <p class="text-xs text-muted-foreground">
        {{
          direction === 'INFLOW'
            ? 'Realisasi pemasukan dihitung berbasis kas masuk yang telah diposting ke jurnal per pos dan kategori.'
            : 'Kategori yang melampaui pagu ditandai Melebihi Pagu dan memicu konfirmasi khusus saat persetujuan pengeluaran kas.'
        }}
      </p>
      <p
        v-if="lines.length === 0"
        class="py-4 text-sm text-muted-foreground"
      >
        {{
          direction === 'INFLOW'
            ? 'Tidak ada baris anggaran pemasukan pada rencana ini.'
            : 'Tidak ada baris anggaran pengeluaran pada rencana ini.'
        }}
      </p>
      <div
        v-else
        class="overflow-x-auto"
      >
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Pos Dana</TableHead>
              <TableHead>Kategori</TableHead>
              <TableHead class="text-right">
                {{ direction === 'INFLOW' ? 'Target Pagu' : 'Pagu' }}
              </TableHead>
              <TableHead class="text-right">
                {{ direction === 'INFLOW' ? 'Realisasi Kas' : 'Realisasi' }}
              </TableHead>
              <TableHead class="text-right">
                {{ direction === 'INFLOW' ? 'Selisih' : 'Sisa Pagu' }}
              </TableHead>
              <TableHead class="text-right">
                {{ direction === 'INFLOW' ? 'Capaian' : 'Serapan' }}
              </TableHead>
              <TableHead v-if="direction === 'OUTFLOW'">Status</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="line in lines"
              :key="`${line.fundId}-${line.categoryId}`"
            >
              <TableCell>{{ line.fundCode }} - {{ line.fundName }}</TableCell>
              <TableCell>
                {{ line.categoryCode }} - {{ line.categoryName }}
              </TableCell>
              <TableCell class="text-right tabular-nums">
                {{ formatRupiah(line.plannedAmount) }}
              </TableCell>
              <TableCell class="text-right font-medium tabular-nums">
                {{ formatRupiah(line.realizedAmount) }}
              </TableCell>
              <TableCell
                class="text-right tabular-nums"
                :class="
                  direction === 'OUTFLOW' && line.remainingAmount < 0
                    ? 'text-destructive'
                    : 'text-foreground'
                "
              >
                {{ formatRupiah(line.remainingAmount) }}
              </TableCell>
              <TableCell class="text-right tabular-nums">
                {{ formatPercent(line.absorptionPercent) }}
              </TableCell>
              <TableCell v-if="direction === 'OUTFLOW'">
                <Badge
                  v-if="line.isOverBudget"
                  variant="destructive"
                >
                  Melebihi Pagu
                </Badge>
                <Badge
                  v-else
                  variant="secondary"
                >
                  Sesuai Pagu
                </Badge>
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
