<script setup lang="ts">
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, h } from 'vue'
import { RouterLink } from 'vue-router'
import { ChevronRight } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  Progress,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { InstitutionDashboard } from '../types'

type CompletenessRow = InstitutionDashboard['scoreCompleteness'][number]

const props = defineProps<{
  rows: CompletenessRow[]
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenTeaching = computed(() => can('teaching-assignments.read'))

function percentOf(row: CompletenessRow): number {
  return row.expected === 0 ? 0 : Math.round((row.filled / row.expected) * 100)
}

const sortedRows = computed(() =>
  [...props.rows].sort((a, b) =>
    compareGrades(a.classroomName, b.classroomName),
  ),
)

const columns: DataTableColumnDef<CompletenessRow>[] = [
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.index + 1),
  },
  {
    accessorKey: 'classroomName',
    header: 'Kelas',
    meta: { align: 'left', strong: true, mobile: 'title', sortKind: 'grade' },
  },
  {
    id: 'filled',
    header: 'Terisi',
    size: 120,
    accessorFn: (row) => row.filled,
    meta: {
      align: 'center',
      mobileLabel: 'Terisi',
      mobileValue: (row: CompletenessRow) => `${row.filled} / ${row.expected}`,
    },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'tabular-nums' },
        `${row.original.filled} / ${row.original.expected}`,
      ),
  },
  {
    id: 'percent',
    header: 'Kelengkapan',
    size: 168,
    accessorFn: percentOf,
    meta: {
      align: 'center',
      mobileLabel: 'Kelengkapan',
      mobileValue: (row: CompletenessRow) => `${percentOf(row)}%`,
    },
    cell: ({ row }) => {
      const pct = percentOf(row.original)
      return h('div', { class: 'flex items-center justify-center gap-2' }, [
        h(Progress, { modelValue: pct, class: 'h-1.5 w-20' }),
        h('span', { class: 'w-9 text-right tabular-nums' }, `${pct}%`),
      ])
    },
  },
]
</script>

<template>
  <Card
    gap="none"
    class="h-full"
  >
    <CardHeader standard>
      <CardTitle size="md">Kelengkapan Nilai per Kelas</CardTitle>
      <Button
        v-if="canOpenTeaching"
        as-child
        variant="ghost"
        size="sm"
      >
        <RouterLink :to="{ name: 'teaching-directory' }">
          Daftar Kelas
          <ChevronRight />
        </RouterLink>
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="sortedRows"
        :is-loading="loading"
        item-label="kelas"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty message="Belum ada penilaian semester ini." />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
