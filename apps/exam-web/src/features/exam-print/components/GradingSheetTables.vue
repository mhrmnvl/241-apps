<script setup lang="ts">
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import { formatPrintDate } from '../format'
import type { SessionPerson } from '../services/gradingSheetService'
import type {
  GradingDayNode,
  GradingSubjectNode,
} from '../utils/gradingSheetTree'
import { buildGradingDayColumns } from './gradingSheetColumns'
import GradingSheetDrillTables from './GradingSheetDrillTables.vue'
import PrintDataTable from './PrintDataTable.vue'
import { buildPrintEventColumns } from './printEventColumns'
import PrintEventFilters from './PrintEventFilters.vue'

const props = defineProps<{
  isExam: boolean
  atEventList: boolean
  activeEvent: ExamEvent | null
  activeDay: GradingDayNode | null
  activeSubject: GradingSubjectNode | null
  activeClass: GradingSchedule | null
  dayId: string | null
  subjectId: string | null
  gradeOptions: string[]
  filteredEvents: ExamEvent[]
  filteredDays: GradingDayNode[]
  filteredSubjects: GradingSubjectNode[]
  filteredClasses: GradingSchedule[]
  filteredPeople: SessionPerson[]
  printTargets: GradingSchedule[]
  semesterId: string
  status: string
  search: string
  gradeFilter: string
  page: number
  pageSize: number
  loading: boolean
  peopleLoading: boolean
}>()

const emit = defineEmits<{
  'update:semesterId': [value: string]
  'update:status': [value: string]
  'update:search': [value: string]
  'update:gradeFilter': [value: string]
  'update:page': [value: number]
  'update:pageSize': [value: number]
  navigate: [
    eventId: string | null,
    dayId?: string | null,
    subjectId?: string | null,
    classId?: string | null,
  ]
  preview: [person: SessionPerson]
  printEvent: [event: ExamEvent]
  printSchedules: [targets: GradingSchedule[], onlyStudentId?: string]
}>()

const eventColumns = buildPrintEventColumns({
  formatDate: formatPrintDate,
  onView: (event) => emit('navigate', event.id),
  onPrint: (event) => emit('printEvent', event),
})
const dayColumns = buildGradingDayColumns({
  onOpen: (day) => emit('navigate', props.activeEvent?.id ?? null, day.id),
  onPrint: (day) =>
    emit(
      'printSchedules',
      day.subjects.flatMap((item) => item.classes),
    ),
})
</script>

<template>
  <PrintDataTable
    v-if="atEventList"
    show-search
    search-label="Cari periode"
    :columns="eventColumns"
    :data="filteredEvents"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="periode"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada periode ujian.'
    "
    @row-click="emit('navigate', $event.id)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  >
    <template #filters>
      <PrintEventFilters
        :semester-id="semesterId"
        :status="status"
        @update:semester-id="emit('update:semesterId', $event)"
        @update:status="emit('update:status', $event)"
      />
    </template>
  </PrintDataTable>
  <GradingSheetDrillTables
    v-else-if="activeDay"
    :is-exam="isExam"
    :active-event="activeEvent"
    :active-day="activeDay"
    :active-subject="activeSubject"
    :active-class="activeClass"
    :day-id="dayId"
    :subject-id="subjectId"
    :grade-options="gradeOptions"
    :filtered-subjects="filteredSubjects"
    :filtered-classes="filteredClasses"
    :filtered-people="filteredPeople"
    :print-targets="printTargets"
    :semester-id="semesterId"
    :search="search"
    :grade-filter="gradeFilter"
    :page="page"
    :page-size="pageSize"
    :loading="loading"
    :people-loading="peopleLoading"
    @update:semester-id="emit('update:semesterId', $event)"
    @update:search="emit('update:search', $event)"
    @update:grade-filter="emit('update:gradeFilter', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @navigate="(e, d, s, c) => emit('navigate', e, d, s, c)"
    @preview="emit('preview', $event)"
    @print-schedules="(t, s) => emit('printSchedules', t, s)"
  />
  <PrintDataTable
    v-else
    show-search
    :hide-pagination="isExam && activeEvent !== null"
    search-label="Cari tanggal"
    :columns="dayColumns"
    :data="filteredDays"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="hari"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada ujian yang dikerjakan siswa pada periode ini.'
    "
    @row-click="emit('navigate', activeEvent?.id ?? null, $event.id)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  >
    <template
      v-if="!isExam"
      #filters
    >
      <AcademicPeriodFilter
        :semester-id="semesterId"
        @update:semester-id="emit('update:semesterId', $event)"
      />
    </template>
  </PrintDataTable>
</template>
