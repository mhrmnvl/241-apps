<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed, h, ref } from 'vue'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import type { StudentScoreSummary, StudentSubjectScore } from '../types'

interface ScoreRow {
  key: string
  no: string
  name: string
  isGroup: boolean
  isChild: boolean
  score: number | null
  predicate: string | null
  isComplete: boolean | null
  children: ScoreRow[]
}

const props = defineProps<{
  scores: StudentSubjectScore[]
  summary: StudentScoreSummary
  studentCount: number
}>()

const collapsed = ref(new Set<string>())
const isExpanded = (row: ScoreRow) =>
  row.isGroup && !collapsed.value.has(row.key)

function toggleGroup(row: ScoreRow) {
  if (!row.isGroup) return
  const next = new Set(collapsed.value)
  if (next.has(row.key)) next.delete(row.key)
  else next.add(row.key)
  collapsed.value = next
}

const scoreRows = computed<ScoreRow[]>(() => {
  const rows: ScoreRow[] = []
  const groups = new Map<string, ScoreRow>()
  for (const s of props.scores) {
    const leaf: ScoreRow = {
      key: s.subjectId,
      no: '',
      name: s.name,
      isGroup: false,
      isChild: false,
      score: s.score,
      predicate: s.predicate,
      isComplete: s.isComplete,
      children: [],
    }
    if (!s.group) {
      leaf.no = String(rows.length + 1)
      rows.push(leaf)
      continue
    }
    let parent = groups.get(s.group)
    if (!parent) {
      parent = {
        key: `group:${s.group}`,
        no: String(rows.length + 1),
        name: s.group,
        isGroup: true,
        isChild: false,
        score: null,
        predicate: null,
        isComplete: null,
        children: [],
      }
      groups.set(s.group, parent)
      rows.push(parent)
    }
    leaf.no = String(parent.children.length + 1)
    leaf.isChild = true
    parent.children.push(leaf)
  }
  return rows
})

const visibleRows = computed<ScoreRow[]>(() =>
  scoreRows.value.flatMap((row) => [
    row,
    ...(isExpanded(row) ? row.children : []),
  ]),
)

const completeText = (value: boolean | null) =>
  value === null ? '-' : value ? 'Tuntas' : 'Belum'

const scoreCell = (
  id: string,
  header: string,
  read: (row: ScoreRow) => string,
): DataTableColumnDef<ScoreRow> => ({
  id,
  header,
  enableSorting: false,
  meta: { align: 'center', mobileLabel: header, mobileValue: read },
  cell: ({ row }) => (row.original.isGroup ? '' : read(row.original)),
})

const scoreColumns: DataTableColumnDef<ScoreRow>[] = [
  {
    id: 'expand',
    header: '',
    enableSorting: false,
    size: 40,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) =>
      row.original.isGroup
        ? h(
            Button,
            {
              variant: 'ghost',
              size: 'icon-xs',
              class: '-ml-1.5 -mr-0.5',
              'aria-label': isExpanded(row.original)
                ? `Tutup ${row.original.name}`
                : `Buka ${row.original.name}`,
              'aria-expanded': isExpanded(row.original),
              onClick: (event: Event) => {
                event.stopPropagation()
                toggleGroup(row.original)
              },
            },
            () => h(isExpanded(row.original) ? ChevronUp : ChevronDown),
          )
        : '',
  },
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => (row.original.isChild ? '' : row.original.no),
  },
  {
    id: 'name',
    header: 'Mata Pelajaran',
    enableSorting: false,
    meta: { align: 'left', strong: true, mobile: 'title' },
    cell: ({ row }) =>
      row.original.isChild
        ? h('div', { class: 'flex gap-2 pl-4' }, [
            h('span', { class: 'w-4 shrink-0' }, row.original.no),
            h('span', { class: 'min-w-0' }, row.original.name),
          ])
        : row.original.name,
  },
  scoreCell('score', 'Nilai', (row) => formatNumber(row.score)),
  scoreCell('predicate', 'Predikat', (row) => row.predicate ?? '-'),
  scoreCell('complete', 'Ketuntasan', (row) => completeText(row.isComplete)),
]

const footerRows = computed(() => [
  ['Jumlah', formatNumber(props.summary.total)],
  ['Rata-rata', formatNumber(props.summary.average)],
  [
    'Peringkat',
    props.summary.rank === null
      ? '-'
      : `${props.summary.rank} dari ${props.studentCount} siswa`,
  ],
])
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Nilai Mata Pelajaran</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="scoreColumns"
        :data="visibleRows"
        item-label="mata pelajaran"
        hide-pagination
        :row-clickable="(row: ScoreRow) => row.isGroup"
        @row-click="toggleGroup"
      >
        <template #footer>
          <TableRow
            v-for="([label, value], index) in footerRows"
            :key="label"
            :class="
              (visibleRows.length + index) % 2 === 0
                ? 'bg-card hover:bg-table-stripe-hover'
                : 'bg-table-stripe hover:bg-table-stripe-hover'
            "
          >
            <TableCell
              :colspan="3"
              class="px-4 py-1 text-right font-medium"
            >
              {{ label }}
            </TableCell>
            <TableCell
              :colspan="3"
              class="px-4 py-1 text-center font-medium"
            >
              {{ value }}
            </TableCell>
          </TableRow>
        </template>
        <template #empty>
          <DataTableEmpty message="Belum ada nilai." />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
