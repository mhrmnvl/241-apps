import { computed, ref, watch, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import type {
  AttendanceFile,
  AttendanceKind,
  AttendanceTarget,
} from '../attendanceFileTypes'
import { attendanceFileService } from '../services/attendanceFileService'

export function useAttendanceScans(
  kind: AttendanceKind,
  eventId: Ref<string | null>,
) {
  const { can } = useRoleGuard()
  const canUpload = computed(() => can('exam-events.manage'))
  const files = ref<AttendanceFile[]>([])
  const target = ref<AttendanceTarget | null>(null)
  const targets = computed(() => (target.value ? [target.value] : []))
  const uploadOpen = computed({
    get: () => target.value !== null,
    set: (open) => {
      if (!open) target.value = null
    },
  })

  async function load() {
    const id = eventId.value
    if (id === null) return
    const result = await attendanceFileService.listAttendanceFiles(id, { kind })
    if (eventId.value !== id) return
    if (result.success) files.value = result.data
    else toast.error(result.error)
  }

  function scanOf(
    place: Pick<AttendanceTarget, 'day' | 'roomId' | 'slotId'>,
  ): AttendanceFile | undefined {
    return files.value.find(
      (file) =>
        file.day === place.day &&
        (file.roomId ?? undefined) === place.roomId &&
        (file.slotId ?? undefined) === place.slotId,
    )
  }

  function download(file: AttendanceFile) {
    if (eventId.value === null) return
    void attendanceFileService.downloadAttendanceFile(eventId.value, file)
  }

  watch(
    eventId,
    () => {
      files.value = []
      target.value = null
      void load()
    },
    { immediate: true },
  )

  return {
    canUpload,
    download,
    load,
    scanOf,
    startUpload: (next: AttendanceTarget) => {
      target.value = next
    },
    targets,
    uploadOpen,
  }
}
