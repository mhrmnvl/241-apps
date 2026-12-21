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
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import type { SessionPerson } from '../services/gradingSheetService'
import { formatEventDate } from '../utils/printViewHelpers'
import PrintDataTable from './PrintDataTable.vue'
import { buildPrintEventColumns } from './printEventColumns'
import PrintEventFilters from './PrintEventFilters.vue'
import {
  buildRecapClassColumns,
  buildRecapSubjectColumns,
  type RecapSubjectNode,
} from './studentRecapColumns'
import { buildRecapPeopleColumns } from './studentRecapPeopleColumns'

const props = defineProps<{
  activeEvent: ExamEvent | null
  activeSubject: RecapSubjectNode | null
  activeClass: GradingSchedule | null
  gradeOptions: string[]
  filteredEvents: ExamEvent[]
  filteredSubjects: RecapSubjectNode[]
  filteredSubjectClasses: GradingSchedule[]
  filteredPeople: SessionPerson[]
  semesterId: string
  status: string
  gradeFilter: string
  search: string
  page: number
  pageSize: number
  loading: boolean
}>()

const emit = defineEmits<{
  'update:semesterId': [value: string]
  'update:status': [value: string]
  'update:gradeFilter': [value: string]
  'update:search': [value: string]
  'update:page': [value: number]
  'update:pageSize': [value: number]
  navigate: [
    eventId: string | null,
    subjectId?: string | null,
    classId?: string | null,
  ]
  printEvent: [event: ExamEvent]
  printTargets: [schedules: GradingSchedule[]]
  scorePreview: [schedule: GradingSchedule]
  personPreview: [person: SessionPerson]
  personPrint: [person: SessionPerson]
}>()

const gradeFieldId = useId()
const eventColumns = buildPrintEventColumns({
  formatDate: formatEventDate,
  onView: (event) => emit('navigate', event.id),
  onPrint: (event) => emit('printEvent', event),
})
const subjectColumns = buildRecapSubjectColumns({
  onOpen: (node) => emit('navigate', props.activeEvent?.id ?? null, node.id),
  onPrint: (node) => emit('printTargets', node.classes),
})
const classColumns = buildRecapClassColumns({
  onOpen: (klass) =>
    emit(
      'navigate',
      props.activeEvent?.id ?? null,
      props.activeSubject?.id ?? null,
      klass.id,
    ),
  onScorePreview: (klass) => emit('scorePreview', klass),
  onPrint: (klass) => emit('printTargets', [klass]),
})
const peopleColumns = buildRecapPeopleColumns({
  onPreview: (person) => emit('personPreview', person),
  onPrint: (person) => emit('personPrint', person),
})
</script>

<template>
  <PrintDataTable
    v-if="!activeEvent"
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
  <PrintDataTable
    v-else-if="activeClass"
    show-search
    hide-pagination
    search-label="Cari siswa"
    :columns="peopleColumns"
    :data="filteredPeople"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="siswa"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada siswa yang menyelesaikan ujian ini.'
    "
    @row-click="emit('personPreview', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  />
  <PrintDataTable
    v-else-if="activeSubject"
    show-search
    hide-pagination
    search-label="Cari kelas"
    :columns="classColumns"
    :data="filteredSubjectClasses"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="kelas"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada ujian pada periode ini.'
    "
    @row-click="emit('navigate', activeEvent.id, activeSubject.id, $event.id)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  >
    <template
      v-if="gradeOptions.length > 0"
      #filters
    >
      <FloatingLabelField
        label="Tingkat"
        :for="gradeFieldId"
        class="w-fit min-w-28"
        floating
      >
        <Select
          :model-value="gradeFilter"
          @update:model-value="
            emit('update:gradeFilter', String($event ?? 'ALL'))
          "
        >
          <SelectTrigger
            :id="gradeFieldId"
            class="w-full"
            ><SelectValue
          /></SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua</SelectItem>
            <SelectItem
              v-for="grade in gradeOptions"
              :key="grade"
              :value="grade"
            >
              {{ gradeText(grade) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
    </template>
  </PrintDataTable>
  <PrintDataTable
    v-else
    show-search
    hide-pagination
    search-label="Cari mata pelajaran"
    :columns="subjectColumns"
    :data="filteredSubjects"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="mata pelajaran"
    :empty-message="
      search
        ? 'Tidak ada data yang cocok dengan pencarian.'
        : 'Belum ada ujian pada periode ini.'
    "
    @row-click="emit('navigate', activeEvent.id, $event.id)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  />
</template>
