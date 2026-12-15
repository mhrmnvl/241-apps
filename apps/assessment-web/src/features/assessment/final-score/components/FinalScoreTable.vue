<script setup lang="ts">
import { computed } from 'vue'
import { Filter } from '@lucide/vue'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  ClassroomScopeFilters,
  type ScopedClassroom,
} from '@/features/lookup/classroom'
import type { Semester } from '@/features/lookup/semester'
import type {
  FinalScoreStudentDto,
  FinalScoreStudentRow,
  FinalScoreSubjectDto,
} from '../types'
import SubjectFilter from './SubjectFilter.vue'
import { buildFinalScoreColumns } from './finalScoreColumns'

const props = defineProps<{
  rows: FinalScoreStudentRow[]
  loading: boolean
  editing: boolean
  draft: Record<string, string>
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classroomOptions: ScopedClassroom[]
  classroomId: string | null
  subjects: FinalScoreSubjectDto[]
  emptyMessage: string
}>()

const emit = defineEmits<{
  updateDraft: [enrollmentId: string, raw: string]
  openStudent: [student: FinalScoreStudentDto]
  openFilter: []
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomIdModel = defineModel<string>('classroomIdModel', {
  required: true,
})
const subjectId = defineModel<string>('subjectId', { required: true })

const columns = computed(() =>
  buildFinalScoreColumns({
    rows: props.rows,
    editing: props.editing,
    draft: props.draft,
    onUpdateDraft: (id, raw) => emit('updateDraft', id, raw),
    onOpenStudent: (student) => emit('openStudent', student),
  }),
)
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="rows"
    :is-loading="loading"
    :pinned-columns="{
      left: ['no', 'name'],
      right: ['score', 'predicate', 'complete', 'actions'],
    }"
    item-label="siswa"
    filter-column="name"
    filter-placeholder="Cari nama siswa"
    hide-pagination
    :row-clickable="() => true"
    @row-click="
      (row: FinalScoreStudentRow) => !editing && emit('openStudent', row)
    "
  >
    <template #filters>
      <ClassroomScopeFilters
        v-model:semester-id="semesterId"
        v-model:grade-id="gradeId"
        v-model:classroom-id="classroomIdModel"
        :semesters="semesters"
        :grade-options="gradeOptions"
        :classrooms="classroomOptions"
        without-all
      />
      <SubjectFilter
        v-model="subjectId"
        :subjects="subjects"
        :disabled="!classroomId || subjects.length === 1"
      />
    </template>
    <template #mobile-filter>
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
