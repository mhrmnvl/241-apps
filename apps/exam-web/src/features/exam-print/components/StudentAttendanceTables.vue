<script setup lang="ts">
import { computed } from 'vue'
import type { ExamEvent } from '@/features/exam-event/types'
import type { AttendanceFile } from '../attendanceFileTypes'
import type {
  AttendanceDay,
  AttendanceRoom,
  AttendanceSubject,
} from '../utils/attendanceUnits'
import PrintDataTable from './PrintDataTable.vue'
import { buildPrintEventColumns } from './printEventColumns'
import PrintEventFilters from './PrintEventFilters.vue'
import {
  buildAttendanceDayColumns,
  buildAttendanceRoomColumns,
  buildAttendanceSubjectColumns,
} from './studentAttendanceColumns'

const props = defineProps<{
  activeEvent: ExamEvent | null
  activeDay: AttendanceDay | null
  activeSubject: AttendanceSubject | null
  filteredEvents: ExamEvent[]
  filteredDays: AttendanceDay[]
  filteredSubjects: AttendanceSubject[]
  filteredRooms: AttendanceRoom[]
  loading: boolean
  semesterId: string
  status: string
  search: string
  page: number
  pageSize: number
  canUpload: boolean
  scanOf: (room: AttendanceRoom) => AttendanceFile | undefined
}>()

const emit = defineEmits<{
  'update:semesterId': [value: string]
  'update:status': [value: string]
  'update:search': [value: string]
  'update:page': [value: number]
  'update:pageSize': [value: number]
  navigate: [
    eventId: string | null,
    dayId?: string | null,
    subjectId?: string | null,
  ]
  preview: [room: AttendanceRoom]
  printEvent: [event: ExamEvent]
  printRooms: [rooms: AttendanceRoom[]]
  upload: [room: AttendanceRoom]
  download: [file: AttendanceFile]
}>()

const eventColumns = buildPrintEventColumns({
  onView: (event) => emit('navigate', event.id),
  onPrint: (event) => emit('printEvent', event),
})
const dayColumns = buildAttendanceDayColumns({
  onOpen: (day) => emit('navigate', props.activeEvent?.id ?? null, day.id),
  onPrint: (day) =>
    emit(
      'printRooms',
      day.subjects.flatMap((item) => item.rooms),
    ),
})
const subjectColumns = buildAttendanceSubjectColumns({
  onOpen: (subject) =>
    emit('navigate', props.activeEvent?.id ?? null, subject.dayKey, subject.id),
  onPrint: (subject) => emit('printRooms', subject.rooms),
})
const roomColumns = computed(() =>
  buildAttendanceRoomColumns({
    onPreview: (room) => emit('preview', room),
    onPrint: (room) => emit('printRooms', [room]),
    scanOf: props.scanOf,
    onDownload: (file) => emit('download', file),
    onUpload: props.canUpload ? (room) => emit('upload', room) : undefined,
  }),
)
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
        ? 'Tidak ada daftar hadir yang cocok dengan pencarian.'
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
    v-else-if="activeSubject"
    show-search
    hide-pagination
    search-label="Cari ruangan atau mapel"
    :columns="roomColumns"
    :data="filteredRooms"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="ruangan"
    :empty-message="
      search
        ? 'Tidak ada daftar hadir yang cocok dengan pencarian.'
        : 'Belum ada jadwal pada periode ini.'
    "
    @row-click="emit('preview', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  />
  <PrintDataTable
    v-else-if="activeDay"
    show-search
    hide-pagination
    search-label="Cari ruangan atau mapel"
    :columns="subjectColumns"
    :data="filteredSubjects"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="mapel"
    :empty-message="
      search
        ? 'Tidak ada daftar hadir yang cocok dengan pencarian.'
        : 'Belum ada jadwal pada periode ini.'
    "
    @row-click="emit('navigate', activeEvent.id, activeDay.id, $event.id)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  />
  <PrintDataTable
    v-else
    show-search
    hide-pagination
    search-label="Cari ruangan atau mapel"
    :columns="dayColumns"
    :data="filteredDays"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :loading="loading"
    item-label="hari"
    :empty-message="
      search
        ? 'Tidak ada daftar hadir yang cocok dengan pencarian.'
        : 'Belum ada jadwal pada periode ini.'
    "
    @row-click="emit('navigate', activeEvent.id, $event.id)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
  />
</template>
