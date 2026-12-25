import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { studentGraduationApi } from '../api/studentGraduationApi'
import type {
  BulkGraduatePayload,
  GraduationPreviewRow,
  GraduationStudentDecision,
} from '../types'

const CANDIDATES_KEY = [
  'academic',
  'student-graduations',
  'candidates',
] as const
const GRADUATIONS_KEY = ['academic', 'student-graduations'] as const

export function useGraduationWorkflow() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const selectedClass = ref('')
  const graduationDate = ref('')
  const decisions = ref<GraduationStudentDecision[]>([])
  const showConfirmDialog = ref(false)
  const isDatePopoverOpen = ref(false)

  const candidatesQuery = useQuery({
    queryKey: CANDIDATES_KEY,
    queryFn: () => studentGraduationApi.candidates(),
  })

  const candidatesError = computed(() =>
    candidatesQuery.error.value
      ? readServiceError(
          candidatesQuery.error.value,
          'Gagal memuat calon lulusan.',
        )
      : null,
  )

  const bulkMutation = useMutation({
    mutationFn: (payload: BulkGraduatePayload) =>
      studentGraduationApi.bulkGraduate(payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: GRADUATIONS_KEY })
    },
  })

  const candidates = computed(() => candidatesQuery.data.value?.students ?? [])
  const graduationTerm = computed(
    () => candidatesQuery.data.value?.academicYear ?? null,
  )

  const formattedGraduationDate = computed(() =>
    graduationDate.value
      ? formatDate(graduationDate.value, 'long')
      : 'Belum diatur',
  )

  const summaryStats = computed(() => {
    let approved = 0
    let declined = 0
    for (const d of decisions.value) {
      if (d.approved) approved++
      else declined++
    }
    return { approved, declined, total: decisions.value.length }
  })

  const previewRows = computed<GraduationPreviewRow[]>(() => {
    if (!selectedClass.value) return []
    return candidates.value
      .filter((c) => c.classroomName === selectedClass.value)
      .map((c) => {
        const d = decisions.value.find((dec) => dec.studentId === c.studentId)
        return {
          studentId: c.studentId,
          nis: c.nis,
          studentName: c.studentName,
          classroomName: c.classroomName,
          approved: d?.approved !== false,
          declineReason: d?.declineReason,
        }
      })
  })

  const canGraduate = computed(
    () =>
      can('graduations.create') &&
      selectedClass.value !== '' &&
      summaryStats.value.total > 0 &&
      !bulkMutation.isPending.value,
  )

  function openConfirmation() {
    if (!graduationDate.value) {
      isDatePopoverOpen.value = true
      toast.warning('Silakan tentukan tanggal kelulusan terlebih dahulu.')
      return
    }
    showConfirmDialog.value = true
  }

  async function confirmGraduate() {
    if (!graduationDate.value) return
    const students = decisions.value
      .filter((d) => d.approved)
      .map((d) => ({ studentId: d.studentId }))
    const held = decisions.value
      .filter((d) => !d.approved)
      .map((d) => ({
        studentId: d.studentId,
        reason: d.declineReason?.trim() || 'Tidak ada alasan yang dicatat',
      }))
    if (students.length === 0 && held.length === 0) return

    try {
      const result = await bulkMutation.mutateAsync({
        graduationDate: graduationDate.value,
        students,
        ...(held.length > 0 ? { held } : {}),
      })
      toast.success(
        `Kelulusan diproses: ${result.graduated} lulus, ${result.held} ditahan, ${result.skipped} dilewati.`,
      )
      showConfirmDialog.value = false
      graduationDate.value = ''
      selectedClass.value = ''
    } catch (err) {
      toast.error(readServiceError(err, 'Gagal memproses kelulusan.'))
    }
  }

  return {
    candidates,
    candidatesError,
    isFetchingCandidates: candidatesQuery.isFetching,
    refetchCandidates: candidatesQuery.refetch,
    graduationTerm,
    isLoadingCandidates: computed(() => candidatesQuery.isPending.value),
    isGraduating: computed(() => bulkMutation.isPending.value),
    selectedClass,
    graduationDate,
    formattedGraduationDate,
    isDatePopoverOpen,
    decisions,
    showConfirmDialog,
    summaryStats,
    previewRows,
    canGraduate,
    openConfirmation,
    confirmGraduate,
  }
}
