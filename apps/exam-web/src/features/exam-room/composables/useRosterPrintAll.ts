import { computed, onMounted, ref } from 'vue'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { openPrintTab, printStack } from '@/features/exam-shared/printDocument'
import { provideCardHeader } from '../components/cardHeader'
import { examRoomService } from '../services/examRoomService'
import type { RoomMonitorParticipant } from '../types'

export interface RoomSheet {
  roomId: string
  roomCode: string
  label: string
  rows: RoomMonitorParticipant[]
  loaded: number
  total: number
}

export interface RosterEventOption {
  id: string
  name: string
  startsAt?: string | null
  type: ExamEvent['type']
  semesterId: string
}

export function useRosterPrintAll(kind: () => 'cards' | 'labels') {
  const events = ref<RosterEventOption[]>([])
  const eventId = ref('')
  const sheets = ref<RoomSheet[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)
  const skippedRooms = ref(0)

  const title = computed(() =>
    kind() === 'cards' ? 'Kartu Peserta' : 'Daftar Meja',
  )
  const participantCount = computed(() =>
    sheets.value.reduce((sum, sheet) => sum + sheet.rows.length, 0),
  )
  const hasRows = computed(() => participantCount.value > 0)
  const printableSheets = computed(() =>
    sheets.value.filter((sheet) => sheet.rows.length > 0),
  )

  function print() {
    openPrintTab()
    void printStack()
  }

  async function loadAll(target: string) {
    if (target === '') {
      sheets.value = []
      skippedRooms.value = 0
      return
    }
    loading.value = true
    error.value = null
    try {
      const rooms = await examEventService.loadRooms(target)
      if (!rooms.success) {
        error.value = rooms.error
        sheets.value = []
        return
      }
      const collected: RoomSheet[] = []
      let skipped = 0
      for (const room of rooms.data) {
        try {
          const roster = await examRoomService.loadRoster(room.id, '')
          collected.push({
            roomId: room.id,
            roomCode: room.code,
            label: `${room.code} · ${room.name}`,
            rows: roster.data,
            loaded: roster.data.length,
            total: roster.total,
          })
        } catch (err: unknown) {
          if (!(err instanceof ServiceRequestError)) throw err
          if (err.response.status !== 403) throw err
          skipped += 1
        }
      }
      sheets.value = collected
      skippedRooms.value = skipped
    } catch {
      error.value =
        'Dokumen tidak dapat dimuat. Periksa koneksi lalu coba lagi.'
      sheets.value = []
    } finally {
      loading.value = false
    }
  }

  async function load() {
    loading.value = true
    error.value = null
    try {
      const result = await examEventService.loadAllEvents()
      if (!result.success) {
        error.value = result.error
        return
      }
      events.value = result.data.map((event) => ({
        id: event.id,
        name: event.name,
        startsAt: event.startsAt,
        type: event.type,
        semesterId: event.semesterId,
      }))
      const active = result.data.find((event) => event.status === 'ACTIVE')
      eventId.value = active?.id ?? result.data[0]?.id ?? ''
    } catch {
      error.value =
        'Dokumen tidak dapat dimuat. Periksa koneksi lalu coba lagi.'
    } finally {
      loading.value = false
    }
    await loadAll(eventId.value)
  }

  async function changeEvent(value: AcceptableValue) {
    eventId.value = typeof value === 'string' ? value : ''
    await loadAll(eventId.value)
  }

  onMounted(load)
  provideCardHeader(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )

  return {
    events,
    eventId,
    loading,
    error,
    skippedRooms,
    title,
    hasRows,
    printableSheets,
    print,
    loadAll,
    changeEvent,
  }
}
