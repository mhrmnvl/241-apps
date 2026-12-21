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
import type { MyDashboardUngradedAssessment } from '../types'

const props = defineProps<{
  assessments: MyDashboardUngradedAssessment[]
  ungradedTotal: number
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canGrade = computed(() => can('student-scores.read'))
const canOpenTeaching = computed(() => can('teaching-assignments.read'))

const hiddenUngraded = computed(
  () => props.ungradedTotal - props.assessments.length,
)

function progressText(row: MyDashboardUngradedAssessment): string {
  return `${row.gradedCount} / ${row.studentCount}`
}

const columns = computed<DataTableColumnDef<MyDashboardUngradedAssessment>[]>(
  () => [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.index + 1),
    },
    {
      accessorKey: 'name',
      header: 'Penilaian',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) =>
        canGrade.value
          ? h(
              RouterLink,
              {
                to: {
                  name: 'student-score-grading',
                  params: { assessmentItemId: row.original.id },
                },
                class: 'hover:text-primary hover:underline',
              },
              () => row.original.name,
            )
          : row.original.name,
    },
    {
      accessorKey: 'subjectName',
      header: 'Mata Pelajaran',
      meta: { align: 'left', mobileLabel: 'Mata Pelajaran' },
    },
    {
      accessorKey: 'classroomCode',
      header: 'Kelas',
      size: 96,
      meta: { align: 'center', mobileLabel: 'Kelas' },
    },
    {
      id: 'progress',
      header: 'Terisi',
      size: 96,
      meta: {
        align: 'center',
        mobileLabel: 'Terisi',
        mobileValue: progressText,
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, progressText(row.original)),
    },
  ],
)
</script>

<template>
  <Card
    gap="none"
    class="h-full"
  >
    <CardHeader standard>
      <CardTitle size="md">Penilaian Belum Selesai</CardTitle>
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
        :data="assessments"
        :is-loading="loading"
        item-label="penilaian"
        hide-pagination
        :page-size="500"
      >
        <template #empty>
          <DataTableEmpty message="Semua penilaian sudah lengkap." />
        </template>
      </DataTable>

      <p
        v-if="hiddenUngraded > 0"
        class="mt-3 text-[var(--text-label)] text-muted-foreground"
      >
        dan {{ hiddenUngraded }} penilaian lainnya
      </p>
    </CardContent>
  </Card>
</template>
