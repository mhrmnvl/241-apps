<script setup lang="ts">
import { computed } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import ScoreListFilters from './ScoreListFilters.vue'
import { buildScoreColumns } from './scoreListColumns'
import type { ExamScore, ExamScoreOption } from '../types'

const props = defineProps<{
  rows: ExamScore[]
  loading: boolean
  emptyMessage: string
  canSemesters: boolean
  activeFiltersCount: number
  periodOptions: ExamScoreOption[]
  gradeOptions: ExamScoreOption[]
  classroomOptions: ExamScoreOption[]
  subjectOptions: ExamScoreOption[]
  nisnByStudent: Map<string, string>
  editing: boolean
  draft: Record<string, string>
}>()

const emit = defineEmits<{
  openFilter: []
  setDraft: [studentId: string, value: string]
}>()

const search = defineModel<string>('search', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const periodKey = defineModel<string>('periodKey', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const subjectId = defineModel<string>('subjectId', { required: true })

const columns = computed(() =>
  buildScoreColumns({
    nisn: (row) => props.nisnByStudent.get(row.studentId) || '-',
    edit: props.editing
      ? {
          value: (row) => props.draft[row.studentId] ?? '',
          set: (row, value) => emit('setDraft', row.studentId, value),
        }
      : null,
  }),
)
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="rows"
    :page-size="500"
    hide-pagination
    :is-loading="loading"
    item-label="nilai"
  >
    <template #filters>
      <ScoreListFilters
        v-model:semester-id="semesterId"
        v-model:period-key="periodKey"
        v-model:grade-id="gradeId"
        v-model:classroom-id="classroomId"
        v-model:subject-id="subjectId"
        :can-semesters="canSemesters"
        :period-options="periodOptions"
        :grade-options="gradeOptions"
        :classroom-options="classroomOptions"
        :subject-options="subjectOptions"
      />
    </template>
    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-48"
        label="Cari siswa"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        v-model="search"
        label="Cari siswa"
        class="w-full"
      />
    </template>
    <template #mobile-filter>
      <Button
        variant="outline"
        class="relative shrink-0"
        @click="emit('openFilter')"
      >
        <Filter class="size-4" />
        Filter
        <span
          v-if="activeFiltersCount"
          class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
        >
          {{ activeFiltersCount }}
        </span>
      </Button>
    </template>
    <template #empty>
      <DataTableEmpty :message="emptyMessage" />
    </template>
  </DataTable>
</template>
