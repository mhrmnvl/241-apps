<script setup lang="ts">
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, onMounted, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import {
  groupReports,
  type RoomReportSummary,
} from '@/features/exam-shared/reportHierarchy'
import { examEventService } from '../services/examEventService'
import type { UserOption } from '../types'
import SupervisorAddDialog from './SupervisorAddDialog.vue'
import SupervisorSubstituteDialog from './SupervisorSubstituteDialog.vue'
import {
  buildSupervisorDayColumns,
  buildSupervisorRoomColumns,
  buildSupervisorSubjectColumns,
} from './supervisorScheduleColumns'

const props = defineProps<{
  eventId: string
  dayId: string | null
  subjectId: string | null
  canSubstitute: boolean
}>()

const emit = defineEmits<{
  navigate: [day: string | null, subject: string | null]
  levelChange: [title: string | null]
}>()

const { hasPermission } = useAuthSession()
const reports = ref<RoomReportSummary[]>([])
const teachers = ref<UserOption[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const generating = ref(false)
const target = ref<RoomReportSummary | null>(null)
const substituteOpen = ref(false)
const addOpen = ref(false)

const days = computed(() => groupReports(reports.value))
const activeDay = computed(
  () => days.value.find((day) => day.id === props.dayId) ?? null,
)
const activeSubject = computed(
  () =>
    activeDay.value?.subjects.find((item) => item.id === props.subjectId) ??
    null,
)

const levelTitle = computed(() => {
  if (activeSubject.value) return activeSubject.value.subjectName
  if (activeDay.value) return formatDate(activeDay.value.startsAt, 'long')
  return null
})

watch(levelTitle, (value) => emit('levelChange', value), { immediate: true })

function openSubstitute(row: RoomReportSummary) {
  target.value = row
  substituteOpen.value = true
}

const dayColumns = buildSupervisorDayColumns((day, subject) =>
  emit('navigate', day, subject),
)
const subjectColumns = buildSupervisorSubjectColumns((day, subject) =>
  emit('navigate', day, subject),
)
const roomColumns = computed(() =>
  buildSupervisorRoomColumns(props.canSubstitute, openSubstitute),
)

async function load() {
  if (props.eventId === '') {
    reports.value = []
    return
  }
  loading.value = true
  const result = await examEventService.loadEventReports(props.eventId)
  loading.value = false
  if (result.success) {
    reports.value = result.data
    error.value = null
  } else {
    reports.value = []
    error.value = result.error
  }
}

async function generateSlots() {
  if (generating.value || props.eventId === '') return
  generating.value = true
  const result = await examEventService.generateSupervisorSlots(props.eventId)
  generating.value = false
  if (result.success) {
    toast.success(
      `${result.data.created} slot dibuat, ${result.data.skipped} dilewati karena sudah ada`,
    )
    await load()
  } else {
    toast.error(result.error)
  }
}

const groupRooms = computed(() => {
  const seen = new Map<string, string>()
  for (const row of activeSubject.value?.rooms ?? []) {
    seen.set(row.roomId, row.roomName)
  }
  return [...seen].map(([id, name]) => ({ id, name }))
})

function openAdd() {
  addOpen.value = true
}

const scheduleText = computed(() => {
  const subject = activeSubject.value
  const day = activeDay.value
  if (subject === null || day === null) return ''
  return `${formatDate(day.startsAt, 'long')} · ${formatTime(subject.startsAt)} - ${formatTime(subject.endsAt)} · ${subject.subjectName}`
})

defineExpose({ generateSlots, openAdd, generating })

watch(() => props.eventId, load)

onMounted(async () => {
  teachers.value = hasPermission('users.read')
    ? await examEventService.loadStaff('EXAM_SUPERVISOR', true)
    : []
  await load()
})
</script>

<template>
  <div class="space-y-4">
    <div
      v-if="error"
      class="space-y-3 rounded-md border p-3 text-control"
      role="alert"
    >
      <p>{{ error }}</p>
      <Button
        variant="outline"
        @click="load()"
      >
        Coba lagi
      </Button>
    </div>

    <DataTable
      v-else-if="activeSubject"
      mobile="cards"
      hide-pagination
      :columns="roomColumns"
      :data="activeSubject.rooms"
      :is-loading="loading"
      item-label="ruangan"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada jadwal pengawas." />
      </template>
    </DataTable>

    <DataTable
      v-else-if="activeDay"
      mobile="cards"
      hide-pagination
      :columns="subjectColumns"
      :data="activeDay.subjects"
      :is-loading="loading"
      item-label="mapel"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada jadwal pengawas." />
      </template>
    </DataTable>

    <DataTable
      v-else
      mobile="cards"
      hide-pagination
      :columns="dayColumns"
      :data="days"
      :is-loading="loading"
      item-label="hari"
    >
      <template #empty>
        <DataTableEmpty
          :message="
            canSubstitute
              ? 'Belum ada slot pengawas. Buat slot ruangan dulu.'
              : 'Belum ada jadwal pengawas.'
          "
        />
      </template>
    </DataTable>

    <SupervisorSubstituteDialog
      v-model:open="substituteOpen"
      :target="target"
      :people="teachers"
      @saved="load()"
    />

    <SupervisorAddDialog
      v-model:open="addOpen"
      :rooms="groupRooms"
      :people="teachers"
      :starts-at="activeSubject?.startsAt ?? ''"
      :ends-at="activeSubject?.endsAt ?? ''"
      :schedule="scheduleText"
      @saved="load()"
    />
  </div>
</template>
