import { computed, ref, type ComputedRef } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type { ExamCategory } from '@/features/exam-shared/examType'
import {
  canManageMakeup,
  canReadMakeup,
} from '@/features/exam-shared/makeupAccess'
import {
  buildScheduleColumns,
  scheduleHasActions,
  type ScheduleColumnOptions,
} from '../components/scheduleColumns'
import { examScheduleService } from '../services/examScheduleService'
import type { ExamSchedule } from '../types'

export function useScheduleListActions(options: {
  category: ComputedRef<ExamCategory | undefined>
  sectionPrefix: ComputedRef<string>
  subjectName: (schedule: ExamSchedule) => string
  scheduleRows: ComputedRef<ExamSchedule[]>
  refresh: () => Promise<void>
}) {
  const router = useRouter()
  const { hasPermission } = useAuthSession()

  const formOpen = ref(false)
  const editing = ref<ExamSchedule | null>(null)
  const cancelTarget = ref<ExamSchedule | null>(null)
  const accessTarget = ref<ExamSchedule | null>(null)
  const makeupTarget = ref<ExamSchedule | null>(null)
  const participantsTarget = ref<ExamSchedule | null>(null)
  const cancelling = ref(false)

  const openCreate = () => {
    void router.push(`${options.sectionPrefix.value}/activities/new`)
  }
  const openEdit = (schedule: ExamSchedule) => {
    editing.value = schedule
    formOpen.value = true
  }

  async function confirmCancel() {
    const target = cancelTarget.value
    if (!target) return
    cancelling.value = true
    const done = await examScheduleService.cancelSchedule(target.id)
    cancelling.value = false
    if (done) {
      cancelTarget.value = null
      await options.refresh()
    }
  }

  const isClasswork = computed(() => options.category.value === 'NON_EXAM')
  const canWriteExam = computed(
    () =>
      hasPermission('exam-schedules.manage-all') ||
      hasPermission('exam-events.manage'),
  )
  const canWriteInCategory = computed(
    () => isClasswork.value || canWriteExam.value,
  )
  const canCreate = computed(
    () => hasPermission('exam-schedules.manage') && canWriteInCategory.value,
  )

  const scheduleOptions = computed<ScheduleColumnOptions>(() => ({
    subjectName: options.subjectName,
    canUpdate:
      canWriteInCategory.value && hasPermission('exam-schedules.update'),
    canCancel:
      canWriteInCategory.value && hasPermission('exam-schedules.cancel'),
    canAccessCode:
      isClasswork.value && hasPermission('exam-schedules.access-code'),
    canSessions: isClasswork.value && hasPermission('exam-sessions.read'),
    canMakeup:
      options.category.value !== undefined &&
      canManageMakeup(options.category.value, hasPermission),
    canParticipants:
      options.category.value !== undefined && canReadMakeup(hasPermission),
    now: () => new Date(),
    onEdit: openEdit,
    onCancel: (schedule) => {
      cancelTarget.value = schedule
    },
    onAccessCode: (schedule) => {
      accessTarget.value = schedule
    },
    onSessions: (schedule) => {
      void router.push({
        path: `${options.sectionPrefix.value}/schedules/${schedule.id}/sessions`,
        query: {
          title: `${options.subjectName(schedule)} · ${schedule.classroomName ?? '-'}`,
          ...(schedule.classroomName
            ? { classroom: schedule.classroomName }
            : {}),
        },
      })
    },
    onMakeup: (schedule) => {
      makeupTarget.value = schedule
    },
    onParticipants: (schedule) => {
      participantsTarget.value = schedule
    },
  }))

  const visibleScheduleColumns = computed(() =>
    buildScheduleColumns(scheduleOptions.value).filter(
      (column) =>
        column.id !== 'date' &&
        (column.id !== 'actions' ||
          options.scheduleRows.value.some((item) =>
            scheduleHasActions(item, scheduleOptions.value),
          )),
    ),
  )

  const canOpenSchedule = () =>
    scheduleOptions.value.canSessions || scheduleOptions.value.canUpdate

  function openSchedule(row: ExamSchedule) {
    if (scheduleOptions.value.canSessions) scheduleOptions.value.onSessions(row)
    else if (scheduleOptions.value.canUpdate) openEdit(row)
  }

  return {
    canCreate,
    openCreate,
    formOpen,
    editing,
    cancelTarget,
    accessTarget,
    makeupTarget,
    participantsTarget,
    cancelling,
    confirmCancel,
    visibleScheduleColumns,
    canOpenSchedule,
    openSchedule,
  }
}
