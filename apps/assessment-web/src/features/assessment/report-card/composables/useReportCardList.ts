import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  classroomApi,
  type ScopedClassroomOption,
} from '@/features/lookup/classroom'
import type { Semester } from '@/features/lookup/semester'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { loadFailure } from '@/shared/api/loadFailure'
import { homeroomApi } from '../../homeroom/api/homeroomApi'
import { useHomeroomClassroom } from '../../homeroom/composables/useHomeroomClassroom'
import { reportCardApi } from '../api/reportCardApi'
import { reportCardKeys } from '../queryKeys'
import type { ReportCardRow } from '../types'

export function useReportCardList() {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const loadClassrooms = async (
    semesterId: string,
  ): Promise<ScopedClassroomOption[]> => {
    if (can('homeroom-records.read')) {
      return homeroomApi.getClassrooms(semesterId || undefined)
    }
    if (!can('classrooms.read')) return []
    const semesters =
      queryClient.getQueryData<Semester[]>([
        'lookup',
        'scoped-classrooms',
        'semesters',
      ]) ?? []
    const academicYearId = semesters.find(
      (s) => s.id === semesterId,
    )?.academicYearId
    const list = await classroomApi.listAll(
      academicYearId ? { academicYearId } : undefined,
    )
    return list.map((c) => ({
      id: c.id,
      code: c.code,
      name: c.name ?? null,
      gradeId: c.gradeId,
      gradeName: c.grade.name,
      gradeLevel: c.grade.level,
    }))
  }

  const scope = useHomeroomClassroom(loadClassrooms, 'report-card-list')

  const classroomId = computed(() =>
    scope.selectedClassroomId.value === EVERY_CLASSROOM
      ? null
      : scope.selectedClassroomId.value,
  )

  const canPublish = computed(() => can('report-cards.publish'))
  const canGenerate = computed(() => can('report-cards.create'))

  const reportCardsQuery = useQuery({
    queryKey: computed(() =>
      reportCardKeys.list(
        classroomId.value ?? '',
        scope.selectedSemesterId.value,
      ),
    ),
    queryFn: async () => {
      const cId = classroomId.value
      const sId = scope.selectedSemesterId.value
      if (!cId || !sId) return { data: [], meta: null }
      if (canGenerate.value) {
        await reportCardApi.bulkGenerateReportCard({
          classroomId: cId,
          semesterId: sId,
        })
      }
      return reportCardApi.listAllReportCards({
        classroomId: cId,
        semesterId: sId,
      })
    },
    enabled: computed(
      () => classroomId.value !== null && scope.selectedSemesterId.value !== '',
    ),
  })

  const rows = computed<ReportCardRow[]>(() =>
    classroomId.value
      ? [...(reportCardsQuery.data.value?.data ?? [])]
          .sort((a, b) =>
            (a.enrollment?.student?.user?.profile?.name ?? '').localeCompare(
              b.enrollment?.student?.user?.profile?.name ?? '',
              'id',
            ),
          )
          .map((reportCard, index) => ({ ...reportCard, no: index + 1 }))
      : [],
  )

  const allPublished = computed(() => {
    const scored = rows.value.filter(
      (row) => row.totalAverage !== null && row.totalAverage !== undefined,
    )
    return scored.length > 0 && scored.every((row) => row.isPublished)
  })

  const loading = computed(
    () =>
      classroomId.value !== null &&
      scope.selectedSemesterId.value !== '' &&
      reportCardsQuery.isPending.value,
  )

  const emptyMessage = computed(() => {
    if (scope.classroomOptions.value.length === 0) {
      return 'Tidak ada kelas yang bisa Anda lihat di semester ini.'
    }
    if (!classroomId.value) return 'Pilih tingkat dan kelas terlebih dahulu.'
    return 'Belum ada siswa di kelas ini.'
  })

  const togglePublishMutation = useMutation({
    mutationFn: ({ id }: { id: string; currentlyPublished: boolean }) =>
      reportCardApi.publishReportCard(id),
    onSuccess: async (_data, vars) => {
      toast.success(
        vars.currentlyPublished
          ? 'Penerbitan rapor dibatalkan.'
          : 'Rapor berhasil diterbitkan.',
      )
      await queryClient.invalidateQueries({ queryKey: reportCardKeys.all })
    },
    onError: (err) =>
      notifyAssessmentError(err, 'Gagal mengubah status penerbitan rapor.'),
  })

  const publishClassMutation = useMutation({
    mutationFn: async () => {
      if (!classroomId.value || !scope.selectedSemesterId.value) return null
      return reportCardApi.publishClass({
        classroomId: classroomId.value,
        semesterId: scope.selectedSemesterId.value,
      })
    },
    onSuccess: async (result) => {
      if (result) {
        const base = `${result.published} rapor diterbitkan.`
        toast.success(
          result.withoutScores
            ? `${base} ${result.withoutScores} belum punya nilai.`
            : base,
        )
      }
      await queryClient.invalidateQueries({ queryKey: reportCardKeys.all })
    },
    onError: (err) =>
      notifyAssessmentError(err, 'Gagal menerbitkan rapor kelas.'),
  })

  const unpublishClassMutation = useMutation({
    mutationFn: async () => {
      if (!classroomId.value || !scope.selectedSemesterId.value) return null
      return reportCardApi.unpublishClass({
        classroomId: classroomId.value,
        semesterId: scope.selectedSemesterId.value,
      })
    },
    onSuccess: async (result) => {
      if (result) {
        toast.success(`${result.unpublished} rapor dikembalikan ke draf.`)
      }
      await queryClient.invalidateQueries({ queryKey: reportCardKeys.all })
    },
    onError: (err) =>
      notifyAssessmentError(err, 'Gagal membatalkan penerbitan rapor kelas.'),
  })

  const isPublishing = computed(
    () =>
      publishClassMutation.isPending.value ||
      unpublishClassMutation.isPending.value,
  )

  return {
    ...scope,
    failure: loadFailure(scope.failure, reportCardsQuery),
    classroomId,
    canPublish,
    rows,
    allPublished,
    loading,
    emptyMessage,
    isPublishing,
    togglePublish: (id: string, currentlyPublished: boolean) =>
      togglePublishMutation.mutateAsync({ id, currentlyPublished }),
    publishClass: () => publishClassMutation.mutateAsync(),
    unpublishClass: () => unpublishClassMutation.mutateAsync(),
  }
}
