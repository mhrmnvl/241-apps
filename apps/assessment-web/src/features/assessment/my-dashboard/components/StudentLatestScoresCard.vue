<script setup lang="ts">
import { computed, h } from 'vue'
import { RouterLink } from 'vue-router'
import { ChevronRight } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
import type { MyDashboardScore } from '../types'

defineProps<{
  scores: MyDashboardScore[]
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenOwnScores = computed(() => can('student-scores.read-own'))

function formatScore(row: MyDashboardScore): string {
  if (row.score === null || row.score === undefined) return 'Belum dinilai'
  return row.maxScore === 100
    ? String(row.score)
    : `${row.score} / ${row.maxScore}`
}

const columns: DataTableColumnDef<MyDashboardScore>[] = [
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.index + 1),
  },
  {
    accessorKey: 'subjectName',
    header: 'Mata Pelajaran',
    meta: { align: 'left', strong: true, mobile: 'title' },
  },
  {
    accessorKey: 'assessmentName',
    header: 'Penilaian',
    meta: { align: 'left', mobileLabel: 'Penilaian' },
  },
  {
    accessorKey: 'score',
    header: 'Nilai',
    size: 112,
    meta: {
      align: 'center',
      mobileLabel: 'Nilai',
      mobileValue: formatScore,
    },
    cell: ({ row }) => {
      const score = row.original.score
      return score === null || score === undefined
        ? h('span', { class: 'text-muted-foreground' }, 'Belum dinilai')
        : h('span', { class: 'tabular-nums' }, formatScore(row.original))
    },
  },
]
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Nilai Terbaru</CardTitle>
      <Button
        v-if="canOpenOwnScores"
        as-child
        variant="ghost"
        size="sm"
      >
        <RouterLink :to="{ name: 'my-scores' }">
          Lihat Semua
          <ChevronRight />
        </RouterLink>
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="scores"
        :is-loading="loading"
        item-label="nilai"
        hide-pagination
        :page-size="500"
      >
        <template #empty>
          <DataTableEmpty message="Belum ada nilai yang masuk." />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
