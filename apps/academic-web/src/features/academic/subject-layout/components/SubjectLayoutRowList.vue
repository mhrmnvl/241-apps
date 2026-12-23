<script setup lang="ts">
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { computed, h } from 'vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import type { LayoutRow } from '../layout/layoutRows'

const props = defineProps<{
  rows: LayoutRow[]
  editing: boolean
}>()

const emit = defineEmits<{
  updateParent: [index: number, value: string]
  move: [index: number, direction: -1 | 1]
}>()

const layoutColumns = computed<DataTableColumnDef<LayoutRow>[]>(() => {
  const columns: DataTableColumnDef<LayoutRow>[] = [
    {
      accessorKey: 'name',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'parentLabel',
      header: 'Sub-kelompok (opsional)',
      meta: {
        align: 'left',
        mobileLabel: 'Sub-kelompok (opsional)',
        mobileValue: (row: LayoutRow) => row.parentLabel || '-',
      },
      cell: ({ row }) =>
        props.editing
          ? h(Input, {
              modelValue: row.original.parentLabel,
              'onUpdate:modelValue': (value: string | number) =>
                emit('updateParent', row.index, String(value)),
              maxlength: 120,
              'aria-label': `Sub-kelompok ${row.original.name}`,
              class: 'w-48',
            })
          : row.original.parentLabel || '-',
    },
  ]

  if (props.editing) {
    columns.push({
      id: 'order',
      header: 'Urutan',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h('div', { class: 'flex gap-2' }, [
          h(
            Button,
            {
              type: 'button',
              variant: 'outline',
              'aria-label': `Naik ${row.original.name}`,
              onClick: () => emit('move', row.index, -1),
            },
            () => 'Naik',
          ),
          h(
            Button,
            {
              type: 'button',
              variant: 'outline',
              'aria-label': `Turun ${row.original.name}`,
              onClick: () => emit('move', row.index, 1),
            },
            () => 'Turun',
          ),
        ]),
    })
  }

  return columns
})
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="layoutColumns"
    :data="rows"
    hide-per-page
    hide-pagination
  >
    <template #empty>
      <DataTableEmpty message="Belum ada mata pelajaran untuk kelas ini." />
    </template>
  </DataTable>
</template>
