import { computed, ref, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type { ExamEvent } from '@/features/exam-event/types'
import {
  filterPrintedRooms,
  type Coverage,
} from '../components/printDocumentColumns'
import { closePrintTab, openPrintTab } from '../printDocument'
import { examPrintService } from '../services/examPrintService'
import type { PrintDocumentKey, PrintPack } from '../types'
import { usePrintDocumentData } from './usePrintDocumentData'
import { usePrintDocumentNav } from './usePrintDocumentNav'
import { ALL_SCOPES, usePrintScope } from './usePrintScope'

export function usePrintDocumentView(doc: Ref<PrintDocumentKey>) {
  const router = useRouter()
  const { hasPermission } = useAuthSession()
  const { scope, printWith } = usePrintScope()
  const data = usePrintDocumentData(doc)

  const canManageEvents = computed(() => hasPermission('exam-events.manage'))
  const printOverridePack = ref<PrintPack | null>(null)
  const resetting = ref(false)
  const confirmingReset = ref(false)
  const printOpen = ref(false)
  const coverage = ref<Coverage>('all')
  const target = ref('')

  const printSourcePack = computed(
    () => printOverridePack.value ?? data.activePack.value,
  )
  const printedRooms = computed(() =>
    filterPrintedRooms(
      printSourcePack.value?.rooms ?? [],
      scope.value,
      data.activeRoom.value,
    ),
  )

  function goTo(nextEventId: string | null, nextRoomId: string | null = null) {
    const params: Record<string, string> = {}
    if (nextEventId !== null) params.eventId = nextEventId
    if (nextEventId !== null && nextRoomId !== null) params.roomId = nextRoomId
    void router.push({ name: `ExamPrint-${doc.value}`, params })
  }

  function goBack() {
    if (data.activeRoom.value && data.activeEvent.value) {
      goTo(data.activeEvent.value.id)
    } else {
      goTo(null)
    }
  }

  function openPrint() {
    if (data.activeRoom.value) {
      void printWith(`room:${data.activeRoom.value.id}`)
      return
    }
    coverage.value = 'all'
    target.value = ''
    printOpen.value = true
  }

  function confirmPrint() {
    printOpen.value = false
    void printWith(target.value === '' ? ALL_SCOPES : target.value)
  }

  function reloadCurrent() {
    if (!data.eventsLoaded.value) void data.loadEvents()
    if (data.eventId.value !== null) void data.loadEventData(data.eventId.value)
  }

  async function printEvent(event: ExamEvent) {
    openPrintTab()
    const packResult =
      data.dataForEvent.value === event.id && data.pack.value !== null
        ? { success: true as const, data: data.pack.value }
        : await examPrintService.loadPack(event.id)
    if (!packResult.success) {
      toast.error(packResult.error)
      closePrintTab()
      return
    }
    if (!packResult.data.rooms.some((room) => room.students.length > 0)) {
      toast.info('Belum ada peserta pada periode ini.')
      closePrintTab()
      return
    }
    printOverridePack.value = packResult.data
    try {
      await printWith(ALL_SCOPES)
    } finally {
      printOverridePack.value = null
    }
  }

  async function confirmReset() {
    confirmingReset.value = false
    const current = data.pack.value
    if (!data.activeEvent.value || current === null) return
    resetting.value = true
    const result = await examPrintService.resetCredentials(
      data.activeEvent.value.id,
      data.activeRoom.value?.id,
    )
    resetting.value = false
    if (!result.success) {
      data.error.value = result.error
      return
    }
    const issued = new Map(
      result.data.items.map((item) => [
        item.studentId,
        { username: item.username, password: item.password },
      ]),
    )
    data.pack.value = {
      ...current,
      rooms: current.rooms.map((room) => ({
        ...room,
        students: room.students.map((student) => ({
          ...student,
          credential:
            issued.get(student.studentId) ?? student.credential ?? null,
        })),
      })),
    }
  }

  usePrintDocumentNav({
    ...data,
    doc,
    definitionTitle: computed(() => data.definition.value.title),
    goTo,
  })
  void data.loadEvents()

  return {
    ...data,
    canManageEvents,
    resetting,
    confirmingReset,
    printOpen,
    coverage,
    target,
    printSourcePack,
    printedRooms,
    goTo,
    goBack,
    openPrint,
    confirmPrint,
    reloadCurrent,
    printEvent,
    confirmReset,
    printWith,
  }
}
