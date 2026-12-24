<script setup lang="ts">
import { computed, h, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import {
  ActionCell,
  DataTable,
  DataTableEmpty,
  SearchInput,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  AcademicPeriodFilter,
  useSemestersQuery,
} from '@/features/lookup/semester'
import { extracurricularApi } from '../api/extracurricularApi'
import { extracurricularQueryKeys } from '../queryKeys'
import type { ExtracurricularScoreSummary } from '../types'

interface ExtracurricularDirectoryRow extends ExtracurricularScoreSummary {
  no: number
}

const router = useRouter()
const semestersQuery = useSemestersQuery()
const selectedSemesterId = ref('')
const search = ref('')

watch(
  () => semestersQuery.data.value,
  (list) => {
    if (!list?.length || selectedSemesterId.value) return
    const active = findActive(list)
    if (active) selectedSemesterId.value = active.id
  },
  { immediate: true },
)

const listQuery = useQuery({
  queryKey: computed(() =>
    extracurricularQueryKeys.list(selectedSemesterId.value),
  ),
  queryFn: () => extracurricularApi.list(selectedSemesterId.value || undefined),
  enabled: computed(
    () => !semestersQuery.isPending.value || Boolean(selectedSemesterId.value),
  ),
})

const rows = computed<ExtracurricularDirectoryRow[]>(() => {
  const keyword = search.value.trim().toLowerCase()
  return [...(listQuery.data.value ?? [])]
    .filter((item) => !keyword || item.name.toLowerCase().includes(keyword))
    .sort((a, b) => a.name.localeCompare(b.name, 'id', { numeric: true }))
    .map((item, idx) => ({ ...item, no: idx + 1 }))
})

function openDetail(id: string) {
  const activeId = findActive(semestersQuery.data.value)?.id
  const query =
    selectedSemesterId.value && selectedSemesterId.value !== activeId
      ? { semesterId: selectedSemesterId.value }
      : undefined
  setTimeout(() => {
    void router.push({ path: `/extracurricular/${id}`, query })
  }, 0)
}

const columns: DataTableColumnDef<ExtracurricularDirectoryRow>[] = [
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.original.no),
  },
  {
    id: 'name',
    header: 'Ekstrakurikuler',
    meta: { align: 'left', strong: true, mobile: 'title' },
    cell: ({ row }) => row.original.name,
  },
  {
    id: 'memberCount',
    header: 'Jumlah Anggota',
    size: 140,
    meta: { align: 'center', mobileLabel: 'Jumlah Anggota' },
    cell: ({ row }) => `${row.original.memberCount} siswa`,
  },
  {
    id: 'scoredCount',
    header: 'Sudah Dinilai',
    size: 140,
    meta: { align: 'center', mobileLabel: 'Sudah Dinilai' },
    cell: ({ row }) =>
      `${row.original.scoredCount}/${row.original.memberCount}`,
  },
  {
    id: 'actions',
    header: 'Aksi',
    size: 72,
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        viewLabel: 'Buka',
        hideEdit: true,
        hideDelete: true,
        onView: () => openDetail(row.original.id),
      }),
  },
]

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Ekstrakurikuler', href: '/extracurricular' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Daftar Ekstrakurikuler</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="rows"
          :is-loading="listQuery.isPending.value"
          item-label="ekstrakurikuler"
          hide-pagination
          :row-clickable="() => true"
          @row-click="(row: ExtracurricularDirectoryRow) => openDetail(row.id)"
        >
          <template #filters>
            <AcademicPeriodFilter
              v-if="(semestersQuery.data.value ?? []).length > 0"
              v-model:semester-id="selectedSemesterId"
              :semesters="semestersQuery.data.value ?? []"
            />
          </template>
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari ekstrakurikuler"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              class="w-full"
              label="Cari ekstrakurikuler"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                search.trim()
                  ? 'Tidak ada ekstrakurikuler yang cocok dengan pencarian.'
                  : 'Belum ada ekstrakurikuler.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
