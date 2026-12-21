<script setup lang="ts">
import { computed, h, ref } from 'vue'
import { Filter } from '@lucide/vue'
import {
  ActionCell,
  DataTable,
  DataTableEmpty,
  SearchInput,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import HomeroomAchievementsDialog from '../components/HomeroomAchievementsDialog.vue'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import { homeroomIdentityColumns } from '../components/homeroomTableColumns'
import { useHomeroomData } from '../composables/useHomeroomData'
import type { HomeroomStudentRow } from '../types'

const selectedStudentId = ref<string | null>(null)
const search = ref('')
const filterOpen = ref(false)
const dialogOpen = ref(false)
const dialogStudent = ref<HomeroomStudentRow | null>(null)

const hr = useHomeroomData(selectedStudentId, {
  includeScores: false,
  includeIdentity: false,
  shared: true,
})

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return hr.rows.value
  return hr.rows.value.filter((row) =>
    `${row.studentName ?? ''} ${row.studentNis ?? ''} ${row.studentNisn ?? ''}`
      .toLowerCase()
      .includes(keyword),
  )
})

function openDialog(student: HomeroomStudentRow) {
  setTimeout(() => {
    dialogStudent.value = student
    dialogOpen.value = true
  }, 0)
}

const columns: DataTableColumnDef<HomeroomStudentRow>[] = [
  ...homeroomIdentityColumns(),
  {
    id: 'achievementCount',
    header: 'Prestasi',
    size: 112,
    meta: { align: 'center', mobileLabel: 'Prestasi' },
    cell: ({ row }) => {
      const count = row.original.achievements?.length ?? 0
      return h(
        'span',
        { class: 'normal-nums' },
        count === 0 ? '-' : `${count} prestasi`,
      )
    },
  },
  {
    id: 'actions',
    header: 'Aksi',
    size: 72,
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        viewLabel: 'Lihat Prestasi',
        hideEdit: true,
        hideDelete: true,
        onView: () => openDialog(row.original),
      }),
  },
]

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Prestasi', href: '/class-teacher/achievements' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Prestasi</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="filteredRows"
          :is-loading="hr.loading.value"
          item-label="siswa"
          hide-pagination
          :page-size="500"
          :row-clickable="() => true"
          @row-click="openDialog"
        >
          <template
            v-if="hr.showFilters.value"
            #filters
          >
            <HomeroomScopeFilters />
          </template>
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari nama, NIS, NISN"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              class="w-full"
              label="Cari nama, NIS, NISN"
            />
          </template>
          <template
            v-if="hr.showFilters.value"
            #mobile-filter
          >
            <Button
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter />
              Filter
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                !hr.classroomId.value
                  ? 'Pilih tingkat dan kelas terlebih dahulu.'
                  : search.trim()
                    ? 'Tidak ada siswa yang cocok dengan pencarian.'
                    : 'Belum ada siswa terdaftar.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <HomeroomAchievementsDialog
      v-model:open="dialogOpen"
      :student="dialogStudent"
    />

    <HomeroomScopeFilterDialog
      v-if="hr.showFilters.value"
      v-model:open="filterOpen"
    />
  </div>
</template>
