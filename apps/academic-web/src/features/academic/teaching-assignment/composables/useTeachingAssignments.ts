import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { curriculumApi } from '@/features/academic/curriculum'
import { curriculumSubjectApi } from '@/features/academic/curriculum-subject'
import { semesterApi } from '@/features/academic/semester'
import { employeeRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { subjectApi } from '@/features/academic/subject'
import { teachingAssignmentApi } from '../api/teachingAssignmentApi'
import { isEveryClassroom } from '../constants/filters'
import {
  toTeachingAssignmentCreatePayload,
  toTeachingAssignmentUpdatePayload,
} from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignmentFormValues } from '../schemas/teachingAssignmentSchema'
import type {
  TeachingAssignment,
  TeachingAssignmentSubjectOption,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const TEACHING_ASSIGNMENTS_QUERY_KEY = [
  'academic',
  'teaching-assignments',
] as const

export function useTeachingAssignments(options: {
  page: Ref<number>
  pageSize: Ref<number>
  selectedClassroomId: Ref<string>
  search: Ref<string>
}) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadAll = computed(() => can('teaching-assignments.read'))
  const canReadOwn = computed(() => can('teaching-assignments.read-own'))
  const canReadAny = computed(() => canReadAll.value || canReadOwn.value)
  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canReadEmployees = computed(() => can('employees.read'))
  const canReadSemesters = computed(() => can('semesters.read'))
  const canReadSubjects = computed(() => can('subjects.read'))

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...TEACHING_ASSIGNMENTS_QUERY_KEY,
      options.page.value,
      options.pageSize.value,
      options.selectedClassroomId.value,
      options.search.value,
      canReadAll.value,
      canReadOwn.value,
    ]),
    queryFn: async () => {
      const search = canReadAll.value ? options.search.value.trim() : ''
      const params = {
        page: options.page.value,
        limit: options.pageSize.value,
        ...(isEveryClassroom(options.selectedClassroomId.value)
          ? {}
          : { classroomId: options.selectedClassroomId.value }),
      }
      if (canReadOwn.value && !search) {
        const mine = await teachingAssignmentApi.listMinePage(params)
        if (mine.data.length > 0 || !canReadAll.value) return mine
      }
      if (!canReadAll.value) {
        return { data: [], meta: { total: 0, page: 1, limit: params.limit } }
      }
      return teachingAssignmentApi.listPage({ ...params, search })
    },
    enabled: canReadAny,
  })

  const classroomsQuery = useQuery({
    queryKey: queryKeys.classroomsAll,
    queryFn: () => classroomApi.list(),
    enabled: canReadClassrooms,
  })

  const employeesQuery = useQuery({
    queryKey: queryKeys.employeeEmployeesActive,
    queryFn: () => employeeRosterApi.list({ isActive: true }),
    enabled: canReadEmployees,
  })

  const semestersQuery = useQuery({
    queryKey: queryKeys.semesters,
    queryFn: () => semesterApi.list(),
    enabled: canReadSemesters,
  })

  const subjectsQuery = useQuery({
    queryKey: queryKeys.teachingAssignmentsAssignableSubjects,
    queryFn: async (): Promise<TeachingAssignmentSubjectOption[]> => {
      if (can('curricula.read') && can('curriculum-subjects.read')) {
        const curricula = await curriculumApi.list().catch(() => [])
        const active = findActive(curricula)
        if (active) {
          const rows = await curriculumSubjectApi.list(active.id)
          return rows
            .map((row) => row.subject)
            .sort((a, b) => a.name.localeCompare(b.name, 'id'))
        }
      }
      if (!canReadSubjects.value) return []
      return subjectApi.list()
    },
    enabled: computed(
      () =>
        canReadSubjects.value ||
        (can('curricula.read') && can('curriculum-subjects.read')),
    ),
  })

  const semesterLabels = computed<Record<string, string>>(() => {
    const map: Record<string, string> = {}
    for (const sem of semestersQuery.data.value ?? []) {
      map[sem.id] =
        `${semesterLabel(sem.type.name)} ${sem.academicYear.name}`.trim()
    }
    return map
  })

  function invalidate() {
    void queryClient.invalidateQueries({
      queryKey: TEACHING_ASSIGNMENTS_QUERY_KEY,
    })
  }

  const saveMutation = useMutation({
    mutationFn: async ({
      editing,
      values,
    }: {
      editing: TeachingAssignment | null
      values: TeachingAssignmentFormValues
    }) => {
      if (editing) {
        await teachingAssignmentApi.update(
          editing.id,
          toTeachingAssignmentUpdatePayload(values),
        )
        return { mode: 'edit' as const }
      }
      const created = await teachingAssignmentApi.create(
        toTeachingAssignmentCreatePayload(values),
      )
      return { mode: 'create' as const, result: created }
    },
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => teachingAssignmentApi.remove(id),
    onSuccess: invalidate,
  })

  async function saveTeachingAssignment(
    editing: TeachingAssignment | null,
    values: TeachingAssignmentFormValues,
  ) {
    const outcome = await saveMutation.mutateAsync({ editing, values })
    if (outcome.mode === 'edit') {
      toast.success('Berhasil memperbarui penugasan mengajar.')
      return
    }
    const { created, skipped } = outcome.result
    toast.success(
      skipped.length > 0
        ? `${created.length} kelas ditambahkan, ${skipped.length} dilewati (sudah ada).`
        : `Berhasil menambah penugasan untuk ${created.length} kelas.`,
    )
  }

  async function deleteTeachingAssignment(id: string): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Penugasan mengajar berhasil dihapus.')
      return true
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal menghapus penugasan mengajar.'),
      )
      return false
    }
  }

  return {
    items: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    employees: computed(() => employeesQuery.data.value ?? []),
    semesters: computed(() => semestersQuery.data.value ?? []),
    subjects: computed(() => subjectsQuery.data.value ?? []),
    semesterLabels,
    canReadAll,
    canReadEmployees,
    isLoading: computed(() => listQuery.isPending.value && canReadAny.value),
    isError: computed(() => listQuery.isError.value),
    isFetching: computed(() => listQuery.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    refetch: () => listQuery.refetch(),
    saveTeachingAssignment,
    deleteTeachingAssignment,
  }
}
