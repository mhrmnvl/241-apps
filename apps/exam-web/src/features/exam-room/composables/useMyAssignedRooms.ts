import { computed, onMounted, ref, watch, type ComputedRef } from 'vue'
import { examRoomService } from '../services/examRoomService'
import type { RoomOverview, RoomReportSummary } from '../types'
import {
  buildMyAssignedRoomRows,
  type MyAssignedRoomRow,
} from '../components/myAssignedRoomColumns'

export function useMyAssignedRooms(enabled: ComputedRef<boolean>) {
  const reports = ref<RoomReportSummary[]>([])
  const rooms = ref<RoomOverview[]>([])
  const loading = ref(false)
  const loaded = ref(false)
  const error = ref<string | null>(null)

  const rows = computed<MyAssignedRoomRow[]>(() =>
    buildMyAssignedRoomRows(reports.value, rooms.value),
  )

  async function refresh() {
    if (!enabled.value) return
    loading.value = true
    error.value = null
    const [reportsRes, overviewRes] = await Promise.all([
      examRoomService.loadReports(),
      examRoomService.loadOverview(),
    ])
    loading.value = false
    loaded.value = true
    if (!reportsRes.success && !overviewRes.success) {
      error.value = overviewRes.error
      reports.value = []
      rooms.value = []
      return
    }
    reports.value = reportsRes.success ? reportsRes.data : []
    rooms.value = overviewRes.success ? overviewRes.data : []
  }

  watch(enabled, (next) => {
    if (next && !loaded.value && !loading.value) void refresh()
  })

  onMounted(() => {
    if (enabled.value) void refresh()
  })

  return { rows, loading, loaded, error, refresh }
}
