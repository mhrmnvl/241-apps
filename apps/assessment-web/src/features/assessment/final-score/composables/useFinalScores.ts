import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { sanitizeDecimalScoreInput } from '@/shared/utils/scoreInput'
import { loadFailure } from '@/shared/api/loadFailure'
import { useHomeroomClassroom } from '../../homeroom/composables/useHomeroomClassroom'
import { finalScoreApi } from '../api/finalScoreApi'
import { finalScoreKeys } from '../queryKeys'
import type { FinalScoreStudentRow } from '../types'
import {
  buildManualScorePayload,
  formatFinalScoreSendStatus,
  printSubjectFinalScore,
} from './finalScoreHelpers'

export function useFinalScores() {
  const queryClient = useQueryClient()
  const scope = useHomeroomClassroom(
    finalScoreApi.getClassrooms,
    'final-scores',
  )

  const selectedSubjectId = ref('')
  const editing = ref(false)
  const draft = ref<Record<string, string>>({})
  const printing = ref(false)

  const classroomId = computed(() =>
    scope.selectedClassroomId.value === EVERY_CLASSROOM
      ? null
      : scope.selectedClassroomId.value,
  )

  const classQuery = useQuery({
    queryKey: computed(() =>
      finalScoreKeys.classroom(
        classroomId.value ?? '',
        scope.selectedSemesterId.value,
      ),
    ),
    queryFn: () =>
      finalScoreApi.getClassroom(
        classroomId.value ?? '',
        scope.selectedSemesterId.value || undefined,
      ),
    enabled: computed(() => classroomId.value !== null),
  })

  const subjects = computed(() =>
    [...(classQuery.data.value?.subjects ?? [])].sort((a, b) =>
      a.name.localeCompare(b.name, 'id'),
    ),
  )

  watch(
    subjects,
    (list) => {
      if (list.length === 1 && list[0])
        selectedSubjectId.value = list[0].subjectId
      else if (!list.some((s) => s.subjectId === selectedSubjectId.value)) {
        selectedSubjectId.value = ''
      }
    },
    { immediate: true },
  )

  watch([selectedSubjectId, classroomId, scope.selectedSemesterId], () => {
    editing.value = false
    draft.value = {}
  })

  const current = computed(() => {
    const subject = subjects.value.find(
      (s) => s.subjectId === selectedSubjectId.value,
    )
    if (!subject || !classroomId.value) return null
    return {
      classroomId: classroomId.value,
      subjectId: subject.subjectId,
      subjectName: subject.name,
      passingScore: subject.passingScore,
      canEditManual: subject.canEditManual,
      teachingAssignmentId: subject.teachingAssignmentId ?? null,
      submission: subject.submission ?? null,
      hasUnsentChanges: subject.hasUnsentChanges,
      students:
        !subject.canEditManual && !subject.submission ? [] : subject.students,
    }
  })

  const sendStatus = computed(() => {
    const target = current.value
    if (!target) return null
    return formatFinalScoreSendStatus(
      target.submission,
      target.canEditManual,
      target.hasUnsentChanges,
    )
  })

  const studentRows = computed<FinalScoreStudentRow[]>(() =>
    [...(current.value?.students ?? [])]
      .sort((a, b) =>
        (a.studentName ?? '').localeCompare(b.studentName ?? '', 'id'),
      )
      .map((student, index) => ({ ...student, no: index + 1 })),
  )

  const loading = computed(
    () => classroomId.value !== null && classQuery.isPending.value,
  )

  const emptyMessage = computed(() => {
    if (scope.classroomOptions.value.length === 0) {
      return 'Tidak ada kelas yang bisa Anda lihat di semester ini.'
    }
    if (!classroomId.value) return 'Pilih tingkat dan kelas terlebih dahulu.'
    if (subjects.value.length === 0) return 'Belum ada nilai di kelas ini.'
    if (!current.value) return 'Pilih mata pelajaran terlebih dahulu.'
    if (!current.value.canEditManual && !current.value.submission) {
      return 'Guru pengampu belum mengirim nilai mapel ini.'
    }
    return 'Belum ada siswa di kelas ini.'
  })

  function startEditing() {
    draft.value = Object.fromEntries(
      (current.value?.students ?? []).map((s) => [
        s.enrollmentId,
        s.manualScore == null ? '' : String(s.manualScore),
      ]),
    )
    editing.value = true
  }

  function updateDraft(enrollmentId: string, raw: string) {
    draft.value[enrollmentId] = sanitizeDecimalScoreInput(raw)
  }

  const saveManualMutation = useMutation({
    mutationFn: async () => {
      const target = current.value
      if (!target) return
      await finalScoreApi.saveManual(
        target.classroomId,
        target.subjectId,
        buildManualScorePayload(target.students, draft.value),
        scope.selectedSemesterId.value || undefined,
      )
    },
    onSuccess: async () => {
      editing.value = false
      toast.success('Nilai ubah disimpan.')
      await queryClient.invalidateQueries({ queryKey: finalScoreKeys.all })
    },
    onError: (err) => notifyAssessmentError(err, 'Gagal menyimpan nilai ubah.'),
  })

  const submitMutation = useMutation({
    mutationFn: async () => {
      const target = current.value
      if (!target) return
      await finalScoreApi.submit(
        target.classroomId,
        target.subjectId,
        scope.selectedSemesterId.value || undefined,
      )
    },
    onSuccess: async () => {
      toast.success('Nilai dikirim ke wali kelas.')
      await queryClient.invalidateQueries({ queryKey: finalScoreKeys.all })
    },
    onError: (err) =>
      notifyAssessmentError(err, 'Gagal mengirim nilai ke wali kelas.'),
  })

  async function print() {
    const target = current.value
    if (!target) return
    printing.value = true
    try {
      await printSubjectFinalScore(
        target.classroomId,
        target.subjectId,
        scope.selectedSemesterId.value || undefined,
      )
    } finally {
      printing.value = false
    }
  }

  return {
    ...scope,
    failure: loadFailure(scope.failure, classQuery),
    classroomId,
    subjects,
    selectedSubjectId,
    current,
    sendStatus,
    studentRows,
    loading,
    emptyMessage,
    editing,
    draft,
    printing,
    saving: saveManualMutation.isPending,
    sending: submitMutation.isPending,
    startEditing,
    updateDraft,
    saveManual: () => saveManualMutation.mutateAsync(),
    sendToHomeroom: () => submitMutation.mutateAsync(),
    print,
  }
}
