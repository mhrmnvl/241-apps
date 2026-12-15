import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toDateInputValue } from '@mts241alikhlash/web-shared/utils/utils'
import { toast } from 'vue-sonner'
import { classroomApi, studentEnrollmentApi } from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { attendanceApi } from '../api/attendanceApi'
import { mergeGateSuggestions } from '../logic/gateSuggestionMerge'
import { attendanceQueryKeys } from '../queryKeys'
import type { AttendanceInputRow, BulkUpsertAttendancePayload } from '../types'

export function useAttendanceInput(activeClassroomId: Ref<string | null>) {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const canSemesters = computed(() => can('semesters.read'))
  const canClassrooms = computed(() => can('classrooms.read'))
  const canEnrollments = computed(() => can('enrollments.read'))
  const canStudents = computed(() => can('students.read'))

  const missingPermissions = computed(() => {
    const missing: string[] = []
    if (!canSemesters.value) missing.push('semesters.read')
    if (!canClassrooms.value) missing.push('classrooms.read')
    if (!canEnrollments.value) missing.push('enrollments.read')
    return missing
  })

  const selectedSemesterId = ref('')
  const selectedDate = ref(toDateInputValue())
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
    queryKey: attendanceQueryKeys.lookupsClassrooms,
    queryFn: () => classroomApi.listAll(),
    enabled: hasRequiredLookups,
  })

  const semesters = computed(() => semestersQuery.data.value ?? [])
  const classrooms = computed(() => classroomsQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || selectedSemesterId.value) return
      const active = list.find((s) => s.isActive) ?? list[0]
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

  watch(
    () => inputQuery.error.value,
    (error) => {
      if (!error) return
      inputRows.value = []
      formError.value = assessmentErrorMessage(
        error,
        'Gagal memuat data kehadiran.',
      )
    },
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
      const message = assessmentErrorMessage(
        error,
        'Gagal menyimpan kehadiran.',
      )
      formError.value = message
      toast.error(message)
      return { success: false, error: message }
    }
  }

  function shiftDate(days: number) {
    const value = selectedDate.value || toDateInputValue()
    const date = new Date(`${value}T00:00:00`)
    date.setDate(date.getDate() + days)
    selectedDate.value = date.toLocaleDateString('en-CA')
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
    isFilterReady,
    lookupsLoading: computed(
      () =>
        (canSemesters.value && semestersQuery.isPending.value) ||
        (canClassrooms.value && classroomsQuery.isPending.value),
    ),
    loading: computed(() => isFilterReady.value && inputQuery.isFetching.value),
    isSaving: saveMutation.isPending,
    shiftDate,
    bulkSaveAttendance,
  }
}
