<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { BackButton, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  SessionRecoveryDialog,
  SessionTimelineDialog,
} from '@/features/exam-room'
import type { RecoveryAction } from '@/features/exam-room/types'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import { buildSessionColumns } from '../components/sessionColumns'
import { examScheduleService } from '../services/examScheduleService'
import type { ScheduleSession } from '../types'

const route = useRoute()
const router = useRouter()
const { hasPermission } = useAuthSession()

const scheduleId = computed(() => String(route.params.scheduleId ?? ''))
const { sectionPrefix } = useRouteCategory()
const schedulesHref = computed(() => `${sectionPrefix.value}/schedules`)
const title = computed(() =>
  typeof route.query.title === 'string' && route.query.title !== ''
    ? route.query.title
    : 'Sesi Ujian',
)

const sessions = ref<ScheduleSession[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const timelineSession = ref<ScheduleSession | null>(null)
const recoverySession = ref<ScheduleSession | null>(null)
const recoveryAction = ref<RecoveryAction>('reopen')

useBreadcrumbs(() => [
  { title: 'Jadwal Ujian', href: schedulesHref.value },
  { title: title.value },
])

const canRelease = computed(() => hasPermission('exam-sessions.release'))
const canRecover = computed(
  () =>
    hasPermission('exam-rooms.technician') ||
    hasPermission('exam-rooms.manage-all'),
)
const canReadHistory = computed(
  () =>
    hasPermission('exam-rooms.supervise') ||
    hasPermission('exam-rooms.technician') ||
    hasPermission('exam-rooms.read-all') ||
    hasPermission('exam-rooms.manage-all'),
)

const columns = computed(() =>
  buildSessionColumns({
    classroomName:
      typeof route.query.classroom === 'string' ? route.query.classroom : null,
    canRelease: canRelease.value,
    onRelease: (session) => {
      recoverySession.value = session
      recoveryAction.value = 'release'
    },
    canRecover: canRecover.value,
    onReset: (session) => {
      recoverySession.value = session
      recoveryAction.value = 'reset'
    },
    canReadHistory: canReadHistory.value,
    onHistory: (session) => {
      timelineSession.value = session
    },
  }),
)

async function load() {
  loading.value = true
  const result = await examScheduleService.loadSessions(scheduleId.value)
  loading.value = false
  if (result.success) {
    sessions.value = result.data
    error.value = null
  } else {
    sessions.value = []
    error.value = result.error
  }
}

watch(scheduleId, () => void load())
onMounted(load)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke Jadwal Ujian"
            @click="router.push(schedulesHref)"
          />
          <CardTitle size="lg">{{ title }}</CardTitle>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <div
          v-if="error"
          class="m-4 space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ error }}</p>
          <Button
            variant="outline"
            @click="load"
          >
            Coba lagi
          </Button>
        </div>
        <DataTable
          v-else
          mobile="cards"
          hide-pagination
          :columns="columns"
          :data="sessions"
          :is-loading="loading"
          item-label="sesi"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada siswa yang memulai ujian ini." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <SessionRecoveryDialog
      :open="recoverySession !== null"
      room-id=""
      :student-id="recoverySession?.studentId ?? null"
      :student-name="recoverySession?.studentName ?? null"
      :session-id="recoverySession?.sessionId ?? null"
      :action="recoveryAction"
      @update:open="(value: boolean) => value || (recoverySession = null)"
      @done="load()"
    />

    <SessionTimelineDialog
      :open="timelineSession !== null"
      :student-name="timelineSession?.studentName ?? null"
      :session-id="timelineSession?.sessionId ?? null"
      @update:open="(value: boolean) => value || (timelineSession = null)"
    />
  </div>
</template>
