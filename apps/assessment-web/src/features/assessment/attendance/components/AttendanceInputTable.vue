<script setup lang="ts">
import { ATTENDANCE_STATUS_LABELS as LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref } from 'vue'
import {
  Button,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  ATTENDANCE_STATUS_OPTIONS,
  summarizeAttendance,
  toAttendanceStatus,
} from '../constants/attendanceStatus'
import type { AttendanceInputRow, AttendanceStatus } from '../types'
import { createAttendanceInputColumns } from './attendanceInputColumns'

const props = defineProps<{
  rows: AttendanceInputRow[]
  loading: boolean
  emptyMessage?: string
}>()

const emit = defineEmits<{ 'update:rows': [value: AttendanceInputRow[]] }>()

const selectedRows = ref<AttendanceInputRow[]>([])
const search = ref('')
const statusFilter = ref<AttendanceStatus | 'ALL' | 'UNDECIDED'>('ALL')

const summary = computed(() => summarizeAttendance(props.rows))

const statusChips = computed<
  {
    key: AttendanceStatus | 'ALL' | 'UNDECIDED'
    label: string
    count: number
  }[]
>(() => [
  { key: 'ALL', label: 'Semua', count: summary.value.total },
  { key: 'PRESENT', label: LABELS.PRESENT, count: summary.value.present },
  { key: 'LATE', label: LABELS.LATE, count: summary.value.late },
  { key: 'EXCUSED', label: LABELS.EXCUSED, count: summary.value.excused },
  { key: 'SICK', label: LABELS.SICK, count: summary.value.sick },
  { key: 'ABSENT', label: LABELS.ABSENT, count: summary.value.absent },
  {
    key: 'UNDECIDED',
    label: 'Perlu Keputusan',
    count: summary.value.undecided,
  },
])

function confirmed(row: AttendanceInputRow): AttendanceInputRow {
  return { ...row, fromGate: false, needsDecision: false }
}

function markAllPresent() {
  emit(
    'update:rows',
    props.rows.map((row) => ({ ...confirmed(row), status: 'PRESENT' })),
  )
}

function handleStatusChange(enrollmentId: string, status: AttendanceStatus) {
  const index = props.rows.findIndex((r) => r.enrollmentId === enrollmentId)
  if (index === -1) return
  const updated = [...props.rows]
  const row = updated[index]
  if (!row) return
  updated[index] = { ...confirmed(row), status }
  emit('update:rows', updated)
}

function handleNoteChange(enrollmentId: string, note: string) {
  const index = props.rows.findIndex((r) => r.enrollmentId === enrollmentId)
  if (index === -1) return
  const updated = [...props.rows]
  const row = updated[index]
  if (!row) return
  updated[index] = { ...confirmed(row), note }
  emit('update:rows', updated)
}

function applyBulkStatus(value: AcceptableValue) {
  const status = toAttendanceStatus(value)
  if (!status || selectedRows.value.length === 0) return
  const selectedIds = new Set(selectedRows.value.map((r) => r.enrollmentId))
  emit(
    'update:rows',
    props.rows.map((row) =>
      selectedIds.has(row.enrollmentId) ? { ...confirmed(row), status } : row,
    ),
  )
}

const columns = computed(() =>
  createAttendanceInputColumns({
    onStatusChange: handleStatusChange,
    onNoteChange: handleNoteChange,
  }),
)

const tableData = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return [...props.rows]
    .sort((a, b) => a.studentName.localeCompare(b.studentName, 'id'))
    .filter((r) => {
      if (statusFilter.value === 'UNDECIDED' && !r.needsDecision) return false
      if (
        statusFilter.value !== 'ALL' &&
        statusFilter.value !== 'UNDECIDED' &&
        r.status !== statusFilter.value
      ) {
        return false
      }
      if (!keyword) return true
      return (
        r.studentName.toLocaleLowerCase('id').includes(keyword) ||
        r.nis.toLocaleLowerCase('id').includes(keyword)
      )
    })
    .map((r) => ({ ...r, id: r.enrollmentId }))
})
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center gap-2">
      <Button
        v-for="chip in statusChips"
        :key="chip.key"
        size="sm"
        :variant="statusFilter === chip.key ? 'default' : 'outline'"
        @click="statusFilter = chip.key"
      >
        {{ chip.label }}
        <span>{{ chip.count }}</span>
      </Button>
    </div>

    <DataTable
      mobile="cards"
      :columns="columns"
      :data="tableData"
      :is-loading="loading"
      item-label="siswa"
      hide-per-page
      hide-pagination
      @selection-change="(rows: AttendanceInputRow[]) => (selectedRows = rows)"
    >
      <template
        v-if="$slots.filters"
        #filters
      >
        <slot name="filters" />
      </template>
      <template
        v-if="rows.length > 0"
        #header-left
      >
        <div class="flex flex-wrap items-center gap-2">
          <Button
            variant="outline"
            @click="markAllPresent"
          >
            Semua Hadir
          </Button>
          <span class="text-control text-muted-foreground">
            {{ selectedRows.length }}/{{ rows.length }} dipilih
          </span>
          <Select
            :disabled="selectedRows.length === 0"
            :model-value="undefined"
            @update:model-value="applyBulkStatus"
          >
            <SelectTrigger class="w-44">
              <SelectValue
                :placeholder="`Ubah status (${selectedRows.length}) ke...`"
              />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="option in ATTENDANCE_STATUS_OPTIONS"
                :key="option.value"
                :value="option.value"
              >
                {{ option.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </template>
      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-48"
          label="Cari nama atau NIS"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          label="Cari nama atau NIS"
          class="w-full"
        />
      </template>
      <template
        v-if="$slots['mobile-filter']"
        #mobile-filter
      >
        <slot name="mobile-filter" />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search.trim()
              ? 'Tidak ada siswa yang cocok dengan pencarian.'
              : (emptyMessage ?? 'Belum ada data siswa.')
          "
        />
      </template>
    </DataTable>
  </div>
</template>
