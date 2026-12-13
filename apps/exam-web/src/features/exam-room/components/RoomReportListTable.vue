<script setup lang="ts">
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { DayGroup, SubjectGroup } from '../composables/useReportHierarchy'
import type { ReportEventOption } from '../composables/useRoomReportList'
import type { RoomReportSummary } from '../types'
import RoomReportDataTable from './RoomReportDataTable.vue'

defineProps<{
  level: 'day' | 'subject' | 'room'
  dayColumns: DataTableColumnDef<DayGroup>[]
  subjectColumns: DataTableColumnDef<SubjectGroup>[]
  roomColumns: DataTableColumnDef<RoomReportSummary>[]
  days: DayGroup[]
  subjects: SubjectGroup[]
  rooms: RoomReportSummary[]
  events: ReportEventOption[]
  eventId: string
  activeEventName: string
  search: string
  page: number
  pageSize: number
  loading: boolean
}>()

const emit = defineEmits<{
  openDay: [row: DayGroup]
  openSubject: [row: SubjectGroup]
  openRoom: [row: RoomReportSummary]
  changeEvent: [value: AcceptableValue]
  openFilter: []
  'update:search': [value: string]
  'update:page': [value: number]
  'update:pageSize': [value: number]
}>()
</script>

<template>
  <RoomReportDataTable
    v-if="level === 'room'"
    :columns="roomColumns"
    :data="rooms"
    item-label="ruangan"
    :events="events"
    :event-id="eventId"
    :active-event-name="activeEventName"
    :search="search"
    :page="page"
    :page-size="pageSize"
    :loading="loading"
    @row-click="emit('openRoom', $event)"
    @change-event="emit('changeEvent', $event)"
    @open-filter="emit('openFilter')"
    @update:search="emit('update:search', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
  />
  <RoomReportDataTable
    v-else-if="level === 'subject'"
    :columns="subjectColumns"
    :data="subjects"
    item-label="mapel"
    :events="events"
    :event-id="eventId"
    :active-event-name="activeEventName"
    :search="search"
    :page="page"
    :page-size="pageSize"
    :loading="loading"
    @row-click="emit('openSubject', $event)"
    @change-event="emit('changeEvent', $event)"
    @open-filter="emit('openFilter')"
    @update:search="emit('update:search', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
  />
  <RoomReportDataTable
    v-else
    :columns="dayColumns"
    :data="days"
    item-label="hari"
    :events="events"
    :event-id="eventId"
    :active-event-name="activeEventName"
    :search="search"
    :page="page"
    :page-size="pageSize"
    :loading="loading"
    @row-click="emit('openDay', $event)"
    @change-event="emit('changeEvent', $event)"
    @open-filter="emit('openFilter')"
    @update:search="emit('update:search', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
  />
</template>
