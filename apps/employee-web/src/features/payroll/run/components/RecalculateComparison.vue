<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { PreviousDraftComparison } from '../types'

const props = defineProps<{ comparison: PreviousDraftComparison }>()

function delta(previous: number, current: number): number {
  return current - previous
}

const hasChanges = computed(() => props.comparison.changedPayslips.length > 0)
</script>

<template>
  <div class="rounded-lg border p-4">
    <h3 class="text-sm font-medium">Perubahan dari draf sebelumnya</h3>

    <p
      v-if="!hasChanges"
      class="mt-2 text-sm text-muted-foreground"
    >
      Tidak ada nilai yang berubah. Total tetap
      {{ formatRupiah(comparison.net) }}.
    </p>

    <Table
      v-else
      class="mt-3"
    >
      <TableHeader>
        <TableRow>
          <TableHead>Pegawai</TableHead>
          <TableHead class="text-right">Sebelum</TableHead>
          <TableHead class="text-right">Sesudah</TableHead>
          <TableHead class="text-right">Selisih</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="change in comparison.changedPayslips"
          :key="change.userId"
        >
          <TableCell>{{ change.displayName ?? change.userId }}</TableCell>
          <TableCell class="text-right text-muted-foreground">
            {{ formatRupiah(change.previousNet) }}
          </TableCell>
          <TableCell class="text-right">
            {{ formatRupiah(change.currentNet) }}
          </TableCell>
          <TableCell class="text-right">
            <Badge
              :variant="
                delta(change.previousNet, change.currentNet) < 0
                  ? 'destructive'
                  : 'secondary'
              "
            >
              {{ delta(change.previousNet, change.currentNet) > 0 ? '+' : ''
              }}{{ formatRupiah(delta(change.previousNet, change.currentNet)) }}
            </Badge>
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
