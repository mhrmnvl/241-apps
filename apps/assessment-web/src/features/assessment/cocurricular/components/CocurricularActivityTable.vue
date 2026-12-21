<script setup lang="ts">
import { computed } from 'vue'
import { Filter } from '@lucide/vue'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  ClassroomScopeFilters,
  type ScopedClassroom,
} from '@/features/lookup/classroom'
import type { Semester } from '@/features/lookup/semester'
import type { CocurricularActivity } from '../types'
import { createCocurricularActivityColumns } from './cocurricularColumns'

const props = defineProps<{
  activities: CocurricularActivity[]
  totalStudents: number
  loading: boolean
  canManage: boolean
  classroomId: string
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classroomOptions: ScopedClassroom[]
  hideFilters?: boolean
  scoredCount: (activity: CocurricularActivity) => number
  onDelete: (activity: CocurricularActivity) => Promise<void>
}>()

const emit = defineEmits<{
  openScoring: [activity: CocurricularActivity]
  edit: [activity: CocurricularActivity]
  send: [activity: CocurricularActivity]
  openFilter: []
}>()

const search = defineModel<string>('search', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomIdModel = defineModel<string>('classroomIdModel', {
  required: true,
})

const columns = computed(() =>
  createCocurricularActivityColumns({
    canManage: () => props.canManage,
    totalStudents: () => props.totalStudents,
    scoredCount: props.scoredCount,
    onSend: (activity) => emit('send', activity),
    onOpenScoring: (activity) => emit('openScoring', activity),
    onEdit: (activity) => emit('edit', activity),
    onDelete: props.onDelete,
  }),
)

const keyword = computed(() => search.value.trim().toLocaleLowerCase('id'))
const shownActivities = computed(() =>
  keyword.value
    ? props.activities.filter((a) =>
        `${a.dimension} ${a.description}`
          .toLocaleLowerCase('id')
          .includes(keyword.value),
      )
    : props.activities,
)
const emptyMessage = computed(() => {
  if (!props.classroomId) return 'Pilih tingkat dan kelas terlebih dahulu.'
  if (keyword.value) return 'Tidak ada kegiatan yang cocok dengan pencarian.'
  return 'Belum ada kegiatan kokurikuler.'
})
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="shownActivities"
    :is-loading="loading"
    item-label="kegiatan"
    hide-pagination
    :row-clickable="() => true"
    @row-click="(row: CocurricularActivity) => emit('openScoring', row)"
  >
    <template
      v-if="!hideFilters"
      #filters
    >
      <ClassroomScopeFilters
        v-model:semester-id="semesterId"
        v-model:grade-id="gradeId"
        v-model:classroom-id="classroomIdModel"
        :semesters="semesters"
        :grade-options="gradeOptions"
        :classrooms="classroomOptions"
        without-all
      />
    </template>
    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-48"
        label="Cari kegiatan"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        v-model="search"
        label="Cari kegiatan"
        class="w-full"
      />
    </template>
    <template
      v-if="!hideFilters"
      #mobile-filter
    >
      <Button
        variant="outline"
        class="shrink-0"
        @click="emit('openFilter')"
      >
        <Filter />
        Filter
      </Button>
    </template>
    <template #empty>
      <DataTableEmpty :message="emptyMessage" />
    </template>
  </DataTable>
</template>
