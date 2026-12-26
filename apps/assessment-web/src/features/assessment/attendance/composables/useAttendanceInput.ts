import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { toast } from 'vue-sonner'
import {
  studentEnrollmentApi,
  toScopedClassrooms,
} from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { loadFailure } from '@/shared/api/loadFailure'
import { attendanceApi } from '../api/attendanceApi'
import { mergeGateSuggestions } from '../logic/gateSuggestionMerge'
import { attendanceQueryKeys } from '../queryKeys'
import type { AttendanceInputRow, BulkUpsertAttendancePayload } from '../types'

export function useAttendanceInput(activeClassroomId: Ref<string | null>) {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const canSemesters = computed(() => can('semesters.read'))
  const canEnrollments = computed(() => can('enrollments.read'))
  const canStudents = computed(() => can('students.read'))

  const missingPermissions = computed(() => {
    const missing: string[] = []
    if (!canSemesters.value) missing.push('semesters.read')
    if (!canEnrollments.value) missing.push('enrollments.read')
    return missing
  })

  const selectedSemesterId = ref('')
  const selectedDate = ref(todayWib())
  const inputRows = ref<AttendanceInputRow[]>([])
  const gateAvailable = ref(true)
  const formError = ref<string | null>(null)

  const hasRequiredLookups = computed(
    () => missingPermissions.value.length === 0,
  )

  const semestersQuery = useQuery({
    queryKey: attendanceQueryKeys.lookupsSemesters,
    queryFn: () => semesterApi.listAll(),
    enabled: hasRequiredLookups,
  })
  const classroomsQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.classrooms(selectedSemesterId.value),
    ),
    queryFn: () => attendanceApi.listClassrooms(selectedSemesterId.value),
    enabled: computed(
      () => hasRequiredLookups.value && Boolean(selectedSemesterId.value),
    ),
  })

  const semesters = computed(() => semestersQuery.data.value ?? [])
  const classrooms = computed(() =>
    toScopedClassrooms(
      (classroomsQuery.data.value ?? []).filter((c) => c.canManage),
    ),
  )

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || selectedSemesterId.value) return
      const active = findActive(list)
      if (active) selectedSemesterId.value = active.id
    },
    { immediate: true },
  )

  const classroomId = computed(() => activeClassroomId.value ?? '')
  const isFilterReady = computed(() =>
    Boolean(
      classroomId.value &&
      selectedSemesterId.value &&
      selectedDate.value &&
      missingPermissions.value.length === 0,
    ),
  )

  const inputQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.input(
        classroomId.value,
        selectedSemesterId.value,
        selectedDate.value,
      ),
    ),
    queryFn: async () => {
      const [enrollments, existing, gate] = await Promise.all([
        studentEnrollmentApi.listAll({
          classroomId: classroomId.value,
          semesterId: selectedSemesterId.value,
        }),
        attendanceApi.listAttendances({
          classroomId: classroomId.value,
          semesterId: selectedSemesterId.value,
          date: selectedDate.value,
        }),
        attendanceApi
          .getGateSuggestions({
            classroomId: classroomId.value,
            semesterId: selectedSemesterId.value,
            date: selectedDate.value,
          })
          .catch(() => null),
      ])
      return {
        gateAvailable: gate?.available ?? false,
        rows: mergeGateSuggestions(enrollments, existing, gate),
      }
    },
    enabled: isFilterReady,
  })

  watch([classroomId, selectedSemesterId, selectedDate], () => {
    formError.value = null
    inputRows.value = []
  })

  watch(
    () => inputQuery.data.value,
    (bundle) => {
      if (!bundle) {
        inputRows.value = []
        return
      }
      gateAvailable.value = bundle.gateAvailable
      inputRows.value = bundle.rows.map((row) => ({ ...row }))
    },
    { immediate: true },
  )

  const saveMutation = useMutation({
    mutationFn: async (payload: BulkUpsertAttendancePayload) =>
      attendanceApi.bulkUpsertAttendances(payload),
    onSuccess: async () => {
      toast.success('Kehadiran berhasil disimpan')
      await queryClient.invalidateQueries({
        queryKey: attendanceQueryKeys.all,
      })
    },
  })

  async function bulkSaveAttendance() {
    if (inputRows.value.length === 0) return { success: false }
    formError.value = null
    try {
      await saveMutation.mutateAsync({
        date: selectedDate.value,
        records: inputRows.value.map((row) => ({
          enrollmentId: row.enrollmentId,
          status: row.status,
          ...(row.note ? { note: row.note } : {}),
        })),
      })
      return { success: true }
    } catch (error: unknown) {
      const message = readServiceError(error, 'Gagal menyimpan kehadiran.')
      formError.value = message
      toast.error(message)
      return { success: false, error: message }
    }
  }

  function shiftDate(days: number) {
    const value = selectedDate.value || todayWib()
    selectedDate.value = todayWib(
      new Date(Date.parse(`${value}T00:00:00+07:00`) + days * 86_400_000),
    )
  }

  return {
    semesters,
    classrooms,
    canStudents,
    missingPermissions,
    selectedSemesterId,
    selectedDate,
    inputRows,
    gateAvailable,
    formError,
    failure: loadFailure(semestersQuery, classroomsQuery, inputQuery),
    isFilterReady,
    lookupsLoading: computed(
      () =>
        (canSemesters.value && semestersQuery.isPending.value) ||
        (Boolean(selectedSemesterId.value) && classroomsQuery.isPending.value),
    ),
    loading: computed(() => isFilterReady.value && inputQuery.isFetching.value),
    isSaving: saveMutation.isPending,
    shiftDate,
    bulkSaveAttendance,
  }
}
