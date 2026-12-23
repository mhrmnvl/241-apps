<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import type { Isak35AccountRow, TriColumnAmount } from '../../shared/types'

withDefaults(
  defineProps<{
    title: string
    items: Isak35AccountRow[]
    totalLabel: string
    total: TriColumnAmount
    emptyLabel?: string
    negate?: boolean
  }>(),
  {
    emptyLabel: 'Tidak ada mutasi pada bagian ini.',
    negate: false,
  },
)

function displayAmount(amount: number, negate: boolean): string {
  const signed = negate && amount > 0 ? -amount : amount
  return formatRupiah(signed)
}
</script>

<template>
  <TableRow class="bg-table-stripe hover:bg-table-stripe">
    <TableCell
      colspan="5"
      class="px-4 py-2 font-semibold text-foreground"
    >
      {{ title }}
    </TableCell>
  </TableRow>

  <TableRow v-if="items.length === 0">
    <TableCell
      colspan="5"
      class="px-4 py-2 text-control text-muted-foreground"
    >
      {{ emptyLabel }}
    </TableCell>
  </TableRow>

  <TableRow
    v-for="item in items"
    :key="item.accountId"
    class="bg-card hover:bg-table-stripe-hover"
  >
    <TableCell class="px-4 py-2 tabular-nums whitespace-nowrap">
      {{ item.accountCode }}
    </TableCell>
    <TableCell class="px-4 py-2">
      {{ item.accountName }}
    </TableCell>
    <TableCell class="px-4 py-2 text-right tabular-nums whitespace-nowrap">
      {{ displayAmount(item.unrestricted, negate) }}
    </TableCell>
    <TableCell class="px-4 py-2 text-right tabular-nums whitespace-nowrap">
      {{ displayAmount(item.restricted, negate) }}
    </TableCell>
    <TableCell
      class="px-4 py-2 text-right font-medium tabular-nums whitespace-nowrap"
    >
      {{ displayAmount(item.total, negate) }}
    </TableCell>
  </TableRow>

  <TableRow class="bg-muted/30 font-medium hover:bg-muted/30">
    <TableCell
      colspan="2"
      class="px-4 py-2"
    >
      {{ totalLabel }}
    </TableCell>
    <TableCell class="px-4 py-2 text-right tabular-nums whitespace-nowrap">
      {{ displayAmount(total.unrestricted, negate) }}
    </TableCell>
    <TableCell class="px-4 py-2 text-right tabular-nums whitespace-nowrap">
      {{ displayAmount(total.restricted, negate) }}
    </TableCell>
    <TableCell
      class="px-4 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
    >
      {{ displayAmount(total.total, negate) }}
    </TableCell>
  </TableRow>
</template>
