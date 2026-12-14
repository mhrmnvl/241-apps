<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import type { SessionPerson } from '../services/gradingSheetService'
import {
  GRADING_ALL,
  type GradingDayNode,
  type GradingSubjectNode,
} from '../utils/gradingSheetTree'
import { buildGradingSubjectColumns } from './gradingSheetColumns'
import {
  buildGradingClassColumns,
  buildGradingPersonColumns,
} from './gradingSheetDetailColumns'
import PrintDataTable from './PrintDataTable.vue'

const props = defineProps<{
  isExam: boolean
  activeEvent: ExamEvent | null
  activeDay: GradingDayNode
  activeSubject: GradingSubjectNode | null
  activeClass: GradingSchedule | null
  dayId: string | null
  subjectId: string | null
  gradeOptions: string[]
  filteredSubjects: GradingSubjectNode[]
  filteredClasses: GradingSchedule[]
  filteredPeople: SessionPerson[]
  printTargets: GradingSchedule[]
  semesterId: string
  search: string
  gradeFilter: string
  page: number
  pageSize: number
  loading: boolean
  peopleLoading: boolean
}>()

const emit = defineEmits<{
  'update:semesterId': [value: string]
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
  printSchedules: [targets: GradingSchedule[], onlyStudentId?: string]
}>()

const gradeFieldId = useId()
const subjectColumns = buildGradingSubjectColumns({
  onOpen: (subject) =>
    emit('navigate', props.activeEvent?.id ?? null, subject.dayKey, subject.id),
  onPrint: (subject) => emit('printSchedules', subject.classes),
})
const classColumns = buildGradingClassColumns({
  onOpen: (klass) =>
    emit(
      'navigate',
      props.activeEvent?.id ?? null,
      props.dayId,
      props.subjectId,
      klass.id,
    ),
  onPrint: (klass) => emit('printSchedules', [klass]),
})
const personColumns = buildGradingPersonColumns({
  onPreview: (person) => emit('preview', person),
  onPrint: (person) =>
    emit('printSchedules', props.printTargets, person.studentId),
})
</script>

<template>
  <PrintDataTable
    v-if="activeClass"
    show-search
    :hide-pagination="isExam && activeEvent !== null"
    search-label="Cari nama atau nomor peserta"
    :columns="personColumns"
    :data="filteredPeople"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading || peopleLoading"
    item-label="siswa"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada siswa yang mengumpulkan ujian pada kelas ini.'
    "
    @row-click="emit('preview', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  />
  <PrintDataTable
    v-else-if="activeSubject"
    show-search
    :hide-pagination="isExam && activeEvent !== null"
    search-label="Cari kelas"
    :columns="classColumns"
    :data="filteredClasses"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="kelas"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada ujian yang dikerjakan siswa pada periode ini.'
    "
    @row-click="
      emit(
        'navigate',
        activeEvent?.id ?? null,
        activeDay.id,
        activeSubject.id,
        $event.id,
      )
    "
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  >
    <template #filters>
      <FloatingLabelField
        label="Tingkat"
        :for="gradeFieldId"
        class="w-fit min-w-28"
        floating
      >
        <Select
          :model-value="gradeFilter"
          @update:model-value="
            emit('update:gradeFilter', String($event ?? GRADING_ALL))
          "
        >
          <SelectTrigger
            :id="gradeFieldId"
            class="w-full"
            ><SelectValue
          /></SelectTrigger>
          <SelectContent>
            <SelectItem :value="GRADING_ALL">Semua</SelectItem>
            <SelectItem
              v-for="grade in gradeOptions"
              :key="grade"
              :value="grade"
            >
              {{ grade }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
    </template>
  </PrintDataTable>
  <PrintDataTable
    v-else
    show-search
    :hide-pagination="isExam && activeEvent !== null"
    search-label="Cari mata pelajaran"
    :columns="subjectColumns"
    :data="filteredSubjects"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="mapel"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada ujian yang dikerjakan siswa pada periode ini.'
    "
    @row-click="
      emit('navigate', activeEvent?.id ?? null, activeDay.id, $event.id)
    "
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
