<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, h, ref, watch } from 'vue'
import { Filter } from '@lucide/vue'
import {
  ActionCell,
  DataTable,
  type DataTableColumnDef,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import HomeroomPersonalDataSection from '../components/HomeroomPersonalDataSection.vue'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import { homeroomIdentityColumns } from '../components/homeroomTableColumns'
import { useHomeroomData } from '../composables/useHomeroomData'
import type { HomeroomStudentRow } from '../types'

const selectedStudentId = ref<string | null>(null)
const search = ref('')
const filterOpen = ref(false)
const hr = useHomeroomData(selectedStudentId, {
  includeScores: false,
  shared: true,
})

watch(hr.classroomId, () => {
  selectedStudentId.value = null
})

const selectedPersonalData = computed(() =>
  hr.editing.value
    ? (hr.personalDataMap.value.get(hr.editing.value.enrollmentId) ?? null)
    : null,
)

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return hr.rows.value
  return hr.rows.value.filter((row) =>
    `${row.studentName ?? ''} ${row.studentNis ?? ''} ${row.studentNisn ?? ''}`
      .toLowerCase()
      .includes(keyword),
  )
})

function formatBirth(row: HomeroomStudentRow): string {
  const bio = hr.personalDataMap.value.get(row.enrollmentId)
  const rawDate = row.birthDate ?? bio?.birthDate
  const date = rawDate ? formatDate(rawDate, 'long') : null
  const place = (row.birthPlace ?? bio?.birthPlace)?.trim()
  const text = [place, date].filter(Boolean).join(', ')
  return text || '-'
}

function openStudent(enrollmentId: string) {
  setTimeout(() => {
    selectedStudentId.value = enrollmentId
  }, 0)
}

const columns: DataTableColumnDef<HomeroomStudentRow>[] = [
  ...homeroomIdentityColumns('Nama Siswa'),
  {
    id: 'birth',
    header: 'Tempat, Tanggal Lahir',
    meta: { align: 'left', mobileLabel: 'Tempat, Tanggal Lahir' },
    cell: ({ row }) =>
      h('span', { class: 'normal-nums' }, formatBirth(row.original)),
  },
  {
    id: 'actions',
    header: 'Aksi',
    size: 72,
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        viewLabel: 'Lihat Detail',
        hideEdit: true,
        hideDelete: true,
        onView: () => openStudent(row.original.enrollmentId),
      }),
  },
]

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Data Siswa', href: '/class-teacher/students' },
  ...(hr.editing.value
    ? [{ title: hr.editing.value.studentName ?? 'Detail Siswa', href: '#' }]
    : []),
])
</script>

<template>
  <PageCard
    :title="
      hr.editing.value
        ? (hr.editing.value.studentName ?? 'Detail Siswa')
        : 'Data Siswa'
    "
    :back-label="hr.editing.value ? 'Kembali ke Data Siswa' : undefined"
    @back="selectedStudentId = null"
  >
    <HomeroomPersonalDataSection
      v-if="hr.editing.value"
      :student="hr.editing.value"
      :student-nisn="hr.studentNisn.value"
      :personal-data="selectedPersonalData"
    />

    <ServiceUnavailable
      v-else-if="hr.failure.isLoadingError.value"
      subject="Daftar siswa"
      message="Terjadi gangguan saat mengambil daftar siswa."
      :retry="hr.failure.refetch"
      :is-retrying="hr.failure.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredRows"
      :is-loading="hr.loading.value"
      item-label="siswa"
      hide-pagination
      :row-clickable="() => true"
      @row-click="
        (row: HomeroomStudentRow) => (selectedStudentId = row.enrollmentId)
      "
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

    <template #dialogs>
      <HomeroomScopeFilterDialog
        v-if="hr.showFilters.value"
        v-model:open="filterOpen"
      />
    </template>
  </PageCard>
</template>
