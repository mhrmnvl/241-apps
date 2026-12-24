<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useSemestersQuery } from '@/features/lookup/semester'
import { teachingAssignmentApi } from '@/features/lookup/teaching-assignment'
import {
  createTeachingDirectoryColumns,
  type TeachingDirectoryRow,
} from '../components/teachingDirectoryColumns'
import TeachingDirectoryFilters from '../components/TeachingDirectoryFilters.vue'
import {
  classroomLabel,
  gradeLevelOf,
  teacherNameOf,
} from '../logic/groupTeachingAssignments'
import { teachingQueryKeys } from '../queryKeys'

const router = useRouter()
const semestersQuery = useSemestersQuery()
const selectedSemesterId = ref<string>('')
const searchQuery = ref('')
const selectedGrade = ref<string>('')
const selectedClassroom = ref<string>('')

watch(
  () => semestersQuery.data.value,
  (list) => {
    if (!list?.length || selectedSemesterId.value) return
    const active = findActive(list)
    if (active) selectedSemesterId.value = active.id
  },
  { immediate: true },
)

const assignmentsQuery = useQuery({
  queryKey: computed(() =>
    teachingQueryKeys.directory(selectedSemesterId.value || null),
  ),
  queryFn: () =>
    teachingAssignmentApi.listAll(
      selectedSemesterId.value
        ? { semesterId: selectedSemesterId.value }
        : undefined,
    ),
  enabled: computed(
    () => !semestersQuery.isPending.value || Boolean(selectedSemesterId.value),
  ),
})

const allAssignments = computed(() => assignmentsQuery.data.value ?? [])

const gradeLevels = computed(() => {
  const levels = new Set<number>()
  for (const item of allAssignments.value) {
    const level = gradeLevelOf(item)
    if (level < Number.MAX_SAFE_INTEGER) levels.add(level)
  }
  return Array.from(levels).sort((a, b) => a - b)
})

const classroomOptions = computed(() => {
  if (!selectedGrade.value) return []
  const map = new Map<string, string>()
  for (const item of allAssignments.value) {
    if (String(gradeLevelOf(item)) !== selectedGrade.value) continue
    map.set(item.classroomId, classroomLabel(item))
  }
  return Array.from(map.entries())
    .map(([id, label]) => ({ id, label }))
    .sort((a, b) => a.label.localeCompare(b.label, 'id', { numeric: true }))
})

watch(selectedSemesterId, () => {
  selectedGrade.value = ''
  selectedClassroom.value = ''
})

watch(selectedGrade, () => {
  selectedClassroom.value = ''
})

const rows = computed<TeachingDirectoryRow[]>(() => {
  if (!selectedGrade.value || !selectedClassroom.value) return []
  const keyword = searchQuery.value.trim().toLowerCase()
  const filtered = allAssignments.value
    .filter((item) => {
      if (item.classroomId !== selectedClassroom.value) return false
      if (!keyword) return true
      return `${item.subject?.name ?? ''} ${teacherNameOf(item)}`
        .toLowerCase()
        .includes(keyword)
    })
    .sort((left, right) =>
      (left.subject?.name ?? '').localeCompare(
        right.subject?.name ?? '',
        'id',
        {
          numeric: true,
        },
      ),
    )

  return filtered.map((item, idx) => ({
    id: item.id,
    no: idx + 1,
    subjectName: item.subject?.name ?? 'Mata Pelajaran',
    teacher: teacherNameOf(item),
  }))
})

const emptyMessage = computed(() => {
  if (!selectedGrade.value) {
    return 'Pilih tingkat dan kelas untuk menampilkan daftar kelas mengajar.'
  }
  if (!selectedClassroom.value) {
    return 'Pilih kelas untuk menampilkan daftar kelas mengajar.'
  }
  if (searchQuery.value.trim()) {
    return 'Tidak ada mata pelajaran yang cocok dengan pencarian.'
  }
  return 'Belum ada mata pelajaran untuk kelas ini.'
})

function openClass(id: string) {
  setTimeout(() => {
    void router.push(`/teaching/${id}`)
  }, 0)
}

const columns = createTeachingDirectoryColumns(openClass)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Daftar Kelas Mengajar</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="rows"
          :is-loading="assignmentsQuery.isPending.value"
          item-label="mata pelajaran"
          hide-pagination
          :row-clickable="() => true"
          @row-click="(row: TeachingDirectoryRow) => openClass(row.id)"
        >
          <template #filters>
            <TeachingDirectoryFilters
              v-model:semester-id="selectedSemesterId"
              v-model:grade="selectedGrade"
              v-model:classroom="selectedClassroom"
              :semesters="semestersQuery.data.value ?? []"
              :grade-levels="gradeLevels"
              :classroom-options="classroomOptions"
            />
          </template>
          <template #header-right>
            <SearchInput
              v-model="searchQuery"
              class="sm:w-48"
              label="Cari mapel atau guru"
              :disabled="!selectedClassroom"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="searchQuery"
              class="w-full"
              label="Cari mapel atau guru"
              :disabled="!selectedClassroom"
            />
          </template>
          <template #empty>
            <DataTableEmpty :message="emptyMessage" />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
