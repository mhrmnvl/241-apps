<script setup lang="ts">
import { computed, h, ref, watch } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  SearchInput,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { toast } from 'vue-sonner'
import { assessmentTypeLabel } from '@/features/assessment/assessment-item/constants/category'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { useMyScoresQuery } from '../composables/useMyScoresQuery'
import type { StudentScoreItem } from '../types'

const { rows, loading, error } = useMyScoresQuery()
const search = ref('')
const page = ref(1)
const pageSize = ref(25)

watch(error, (err) => {
  if (err) {
    toast.error(assessmentErrorMessage(err, 'Gagal memuat nilai Anda.'))
  }
})

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  if (!keyword) return rows.value
  return rows.value.filter((row) => {
    const subject = row.assessmentItem?.teachingAssignment?.subject?.name ?? ''
    const assessment = row.assessmentItem?.name ?? ''
    const teacher =
      row.assessmentItem?.teachingAssignment?.employee?.user?.profile?.name ??
      ''
    return [subject, assessment, teacher].some((value) =>
      value.toLocaleLowerCase('id').includes(keyword),
    )
  })
})

function typeText(row: StudentScoreItem): string {
  const type = row.assessmentItem?.type
  return type ? assessmentTypeLabel(type) : '-'
}

function scoreText(row: StudentScoreItem): string {
  return row.score === null || row.score === undefined
    ? 'Belum dinilai'
    : String(row.score)
}

const columns: DataTableColumnDef<StudentScoreItem>[] = [
  {
    id: 'subject',
    header: 'Mata Pelajaran',
    meta: { align: 'left', strong: true, mobileLabel: 'Mata Pelajaran' },
    cell: ({ row }) =>
      row.original.assessmentItem?.teachingAssignment?.subject?.name ?? '-',
  },
  {
    id: 'employee',
    header: 'Guru Pengampu',
    meta: {
      align: 'left',
      mobileLabel: 'Guru Pengampu',
      mobileValue: (row: StudentScoreItem) =>
        row.assessmentItem?.teachingAssignment?.employee?.user?.profile?.name ??
        '-',
    },
    cell: ({ row }) =>
      row.original.assessmentItem?.teachingAssignment?.employee?.user?.profile
        ?.name ?? '-',
  },
  {
    id: 'assessment',
    header: 'Penilaian',
    meta: {
      align: 'left',
      mobileLabel: 'Penilaian',
      mobileValue: (row: StudentScoreItem) => row.assessmentItem?.name ?? '-',
    },
    cell: ({ row }) => row.original.assessmentItem?.name ?? '-',
  },
  {
    id: 'type',
    header: 'Jenis',
    meta: {
      align: 'center',
      mobileLabel: 'Jenis',
      mobileValue: typeText,
    },
    cell: ({ row }) => {
      const type = row.original.assessmentItem?.type
      if (!type) return '-'
      return h(Badge, { variant: 'secondary' }, () => assessmentTypeLabel(type))
    },
  },
  {
    accessorKey: 'score',
    header: 'Nilai',
    meta: {
      align: 'center',
      mobileLabel: 'Nilai',
      mobileValue: scoreText,
    },
    cell: ({ row }) => {
      const score = row.original.score
      return score === null || score === undefined
        ? h('span', { class: 'text-muted-foreground' }, 'Belum dinilai')
        : h('span', {}, String(score))
    },
  },
]

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}

watch(search, () => {
  page.value = 1
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Nilai Saya</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="filteredRows"
          :page="page"
          :page-size="pageSize"
          :is-loading="loading"
          item-label="nilai"
          @update:page="page = $event"
          @update:page-size="changePageSize"
        >
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari mapel atau penilaian"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              label="Cari mapel atau penilaian"
              class="w-full"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                search.trim()
                  ? 'Tidak ada nilai yang cocok dengan pencarian.'
                  : 'Belum ada penilaian untuk Anda pada semester ini. Nilai muncul di sini setelah guru membuat penilaian dan mengisinya.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
