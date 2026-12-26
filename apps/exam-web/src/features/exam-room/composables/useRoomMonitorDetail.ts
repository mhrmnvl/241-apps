import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRoute, useRouter, type LocationQueryValue } from 'vue-router'
import { toast } from 'vue-sonner'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { buildRoomParticipantColumns } from '../components/roomParticipantColumns'
import { abilitiesFor, examRoomService } from '../services/examRoomService'
import type { RoomMonitorParticipant, SupervisorSlotRow } from '../types'
import { useRoomMonitor } from './useRoomMonitor'
import { useRoomRecovery } from './useRoomRecovery'

const paramText = (
  value: LocationQueryValue | LocationQueryValue[] | undefined,
): string | null => (typeof value === 'string' && value !== '' ? value : null)

export function useRoomMonitorDetail() {
  const route = useRoute()
  const router = useRouter()
  const { user } = useAuthSession()
  const { can } = useRoleGuard()

  const roomId = computed(() => String(route.params.roomId ?? ''))
  const activeSlotId = ref('')
  const slotId = computed(() =>
    typeof route.query.slot === 'string' && route.query.slot !== ''
      ? route.query.slot
      : activeSlotId.value,
  )

  const monitor = useRoomMonitor({ roomId, slotId })
  monitor.pageSize.value = PAGINATION.FETCH_PAGE_SIZE
  const abilities = computed(() => abilitiesFor(can))

  const notePicker = ref(false)
  const filterOpen = ref(false)
  const rotateTokenOpen = ref(false)
  const extendRoomOpen = ref(false)
  const noteRefresh = ref(0)
  const activeSlot = ref<{ startsAt: string; endsAt: string } | null>(null)
  const noSlotAssigned = ref(false)

  const timelineTarget = ref<RoomMonitorParticipant | null>(null)
  const absenceTarget = ref<RoomMonitorParticipant | null>(null)
  const fieldNoteTarget = ref<RoomMonitorParticipant | null>(null)
  const recovery = useRoomRecovery()

  function changed() {
    void monitor.refresh()
    noteRefresh.value += 1
  }

  const title = computed(() => {
    const current = monitor.room.value
    return current === null
      ? 'Ruang Ujian'
      : `${current.code} · ${current.name}`
  })

  const tokenMinutes = computed(() => {
    const current = monitor.token.value
    if (current === null) return null
    const left = new Date(current.expiresAt).getTime() - monitor.nowMs.value
    return Math.max(0, Math.ceil(left / 60000))
  })

  useBreadcrumbs(() => [
    { title: 'Monitoring', href: '/exam/rooms' },
    { title: title.value },
  ])

  const columns = computed(() =>
    buildRoomParticipantColumns({
      ...abilities.value,
      onTimeline: (row) => {
        timelineTarget.value = row
      },
      onAbsence: (row) => {
        absenceTarget.value = row
      },
      onFieldNote: (row) => {
        fieldNoteTarget.value = row
      },
      onRelease: (row) => recovery.openRecovery(row, 'release'),
      onReopen: (row) => recovery.openRecovery(row, 'reopen'),
      onReset: (row) => recovery.openRecovery(row, 'reset'),
      onExtendTime: (row) => recovery.openRecovery(row, 'extend-time'),
      onAllowLate: (row) => recovery.openRecovery(row, 'allow-late'),
    }),
  )

  async function copyToken() {
    const current = monitor.token.value
    if (current === null) return
    try {
      await navigator.clipboard.writeText(current.accessCode)
      toast.success('Token ruangan disalin.')
    } catch {
      toast.error('Token tidak dapat disalin.')
    }
  }

  async function loadActiveSlot() {
    let slots: SupervisorSlotRow[]
    try {
      slots = await examRoomService.loadSupervisors(roomId.value)
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat jadwal pengawas ruangan ini.')
      return
    }
    const current = slots.find((slot) => slot.lifecycle === 'OPEN')
    const mine = slots.filter(
      (slot) =>
        slot.actualUserId === user.value?.id ||
        slot.scheduledUserId === user.value?.id,
    )
    const mineNow = mine.find((slot) => slot.slotId === current?.slotId)
    const next = mine.find((slot) => slot.lifecycle === 'UPCOMING')
    const past = mine
      .filter((slot) => slot.lifecycle === 'FINISHED')
      .sort(
        (a, b) =>
          new Date(b.startsAt).getTime() - new Date(a.startsAt).getTime(),
      )[0]
    const byStart = [...slots].sort(
      (a, b) => new Date(a.startsAt).getTime() - new Date(b.startsAt).getTime(),
    )
    const upcoming = byStart.find((slot) => slot.lifecycle === 'UPCOMING')
    const latest = byStart
      .filter((slot) => slot.lifecycle === 'FINISHED')
      .at(-1)
    const overview =
      abilities.value.recover || can('exam-rooms.read-all')
        ? (current ?? upcoming ?? latest ?? slots[0])
        : undefined
    activeSlotId.value =
      overview?.slotId ?? mineNow?.slotId ?? next?.slotId ?? past?.slotId ?? ''
    activeSlot.value =
      slots.find((slot) => slot.slotId === activeSlotId.value) ?? null
    noSlotAssigned.value = activeSlotId.value === ''
  }

  onMounted(async () => {
    monitor.start()
    await loadActiveSlot()
  })
  onUnmounted(() => monitor.stop())

  const periodId = computed(() => paramText(route.query.event))
  const dayId = computed(() => paramText(route.query.day))
  const subjectId = computed(() => paramText(route.query.subject))

  const backTarget = computed(() => {
    const parts = [periodId.value, dayId.value, subjectId.value]
      .filter((part): part is string => part !== null)
      .map(encodeURIComponent)
    if (route.query.from === 'monitoring') {
      return parts.length === 0
        ? '/exam/monitoring'
        : `/exam/monitoring/${parts.join('/')}`
    }
    return periodId.value
      ? `/exam/rooms/period/${parts.join('/')}`
      : '/exam/rooms'
  })

  const backLabel = computed(() =>
    route.query.from === 'monitoring'
      ? 'Kembali ke Monitoring Semua Ruang'
      : 'Kembali ke Monitoring',
  )

  return {
    router,
    roomId,
    slotId,
    monitor,
    abilities,
    notePicker,
    filterOpen,
    rotateTokenOpen,
    extendRoomOpen,
    noteRefresh,
    activeSlot,
    noSlotAssigned,
    timelineTarget,
    absenceTarget,
    fieldNoteTarget,
    recovery,
    tokenMinutes,
    columns,
    backTarget,
    backLabel,
    changed,
    copyToken,
  }
}
