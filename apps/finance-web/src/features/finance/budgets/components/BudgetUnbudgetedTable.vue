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
import { CATEGORY_DIRECTION_LABELS } from '../../shared/config'
import type { BudgetRealizationResponse } from '../../shared/types'

defineProps<{
  lines: BudgetRealizationResponse['unbudgetedLines']
}>()
</script>

<template>
  <Card
    gap="none"
    data-testid="budget-unbudgeted-section"
  >
    <CardHeader standard>
      <CardTitle size="md">Realisasi di Luar Pagu RAPBM</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <p class="text-xs text-muted-foreground">
        Transaksi aktual yang diposting pada pos dan kategori yang belum
        dianggarkan dalam rencana ini.
      </p>
      <p
        v-if="lines.length === 0"
        class="py-4 text-sm text-muted-foreground"
      >
        Tidak ada realisasi di luar pagu RAPBM selama periode ini.
      </p>
      <div
        v-else
        class="overflow-x-auto"
      >
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Arah</TableHead>
              <TableHead>Pos Dana</TableHead>
              <TableHead>Kategori</TableHead>
              <TableHead class="text-right">Realisasi Aktual</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="line in lines"
              :key="`${line.direction}-${line.fundId}-${line.categoryId}`"
            >
              <TableCell>
                <Badge variant="outline">
                  {{ CATEGORY_DIRECTION_LABELS[line.direction] }}
                </Badge>
              </TableCell>
              <TableCell>{{ line.fundCode }} - {{ line.fundName }}</TableCell>
              <TableCell>
                {{ line.categoryCode }} - {{ line.categoryName }}
              </TableCell>
              <TableCell class="text-right font-medium tabular-nums">
                {{ formatRupiah(line.realizedAmount) }}
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
