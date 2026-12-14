<script setup lang="ts">
import { computed, h } from 'vue'
import { DataTable, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import ManualScoreMark from '@/shared/components/ManualScoreMark.vue'
import type { FinalScoreItemDto } from '../types'

interface ItemRow extends FinalScoreItemDto {
  no: number
}

const props = defineProps<{
  items: FinalScoreItemDto[]
}>()

const fmt = (value: number | null | undefined) =>
  value === null || value === undefined
    ? '-'
    : new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 }).format(value)

const rows = computed<ItemRow[]>(() =>
  props.items.map((item, index) => ({ ...item, no: index + 1 })),
)

const totalValue = computed(() =>
  props.items.reduce((sum, item) => sum + item.value, 0),
)

const scoreText = (row: ItemRow) =>
  row.score === null || row.score === undefined
    ? 'Kosong'
    : row.maxScore === 100
      ? fmt(row.score)
      : `${fmt(row.score)} / ${fmt(row.maxScore)}`

const columns: DataTableColumnDef<ItemRow>[] = [
  { id: 'no', header: 'No', cell: ({ row }) => row.original.no },
  {
    id: 'name',
    header: 'Penilaian',
    meta: {
      align: 'left',
      strong: true,
      mobile: 'title',
      sortValue: (row: ItemRow) => row.name,
    },
    cell: ({ row }) => row.original.name,
  },
  {
    id: 'score',
    header: 'Skor',
    enableSorting: false,
    meta: { align: 'center', mobileLabel: 'Skor', mobileValue: scoreText },
    cell: ({ row }) =>
      row.original.adjusted
        ? h(ManualScoreMark, {
            score: scoreText(row.original),
            original: fmt(row.original.originalScore ?? null),
          })
        : scoreText(row.original),
  },
  {
    id: 'value',
    header: 'Nilai (0-100)',
    enableSorting: false,
    meta: {
      align: 'center',
      mobileLabel: 'Nilai (0-100)',
      mobileValue: (row: ItemRow) => row.value,
    },
    cell: ({ row }) => row.original.value,
  },
]
</script>

<template>
  <div class="pl-20">
    <DataTable
      :columns="columns"
      :data="rows"
      hide-pagination
    >
      <template #footer>
        <TableRow
          :class="
            items.length % 2 === 0
              ? 'bg-card hover:bg-table-stripe-hover'
              : 'bg-table-stripe hover:bg-table-stripe-hover'
          "
        >
          <TableCell
            :colspan="3"
            class="px-4 py-1 text-right font-medium"
          >
            Jumlah
          </TableCell>
          <TableCell class="px-4 py-1 text-center font-medium">
            {{ fmt(totalValue) }}
          </TableCell>
        </TableRow>
      </template>
    </DataTable>
  </div>
</template>
