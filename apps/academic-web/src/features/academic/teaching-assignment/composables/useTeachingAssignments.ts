import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { useAcademicPeriod } from '@/features/academic/shared/useAcademicPeriod'
import { employeeRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { teachingAssignmentApi } from '../api/teachingAssignmentApi'
import { isEveryClassroom } from '../constants/filters'
import {
  toTeachingAssignmentCreatePayload,
  toTeachingAssignmentUpdatePayload,
} from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignmentFormValues } from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignment } from '../types'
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
  const period = useAcademicPeriod()

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...TEACHING_ASSIGNMENTS_QUERY_KEY,
      options.page.value,
      options.pageSize.value,
      options.selectedClassroomId.value,
      period.semesterId.value,
      options.search.value,
      canReadAll.value,
      canReadOwn.value,
    ]),
    queryFn: async () => {
      const search = canReadAll.value ? options.search.value.trim() : ''
      const params = {
        page: options.page.value,
        limit: options.pageSize.value,
        semesterId: period.semesterId.value,
        ...(isEveryClassroom(options.selectedClassroomId.value)
          ? {}
          : { classroomId: options.selectedClassroomId.value }),
      }
      if (canReadAll.value)
        return teachingAssignmentApi.listPage({ ...params, search })
      return teachingAssignmentApi.listMinePage(params)
    },
    enabled: computed(() => canReadAny.value && period.ready.value),
  })

  const classroomsQuery = useQuery({
    queryKey: computed(() => [...queryKeys.classroomsAll, period.yearId.value]),
    queryFn: () => classroomApi.list({ academicYearId: period.yearId.value }),
    enabled: computed(() => canReadClassrooms.value && period.ready.value),
  })

  const employeesQuery = useQuery({
    queryKey: queryKeys.employeeEmployeesActive,
    queryFn: () => employeeRosterApi.list({ isActive: true }),
    enabled: canReadEmployees,
  })

  const semesterLabels = computed<Record<string, string>>(() => {
    const map: Record<string, string> = {}
    for (const sem of period.semesters.value) {
      map[sem.id] = `${sem.type.name} ${sem.academicYear.name}`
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

  async function deleteTeachingAssignment(
    id: string,
    showError = (message: string) => {
      toast.error(message)
    },
  ): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Penugasan mengajar berhasil dihapus.')
      return true
    } catch (error: unknown) {
      showError(readServiceError(error, 'Gagal menghapus penugasan mengajar.'))
      return false
    }
  }

  return {
    items: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    employees: computed(() => employeesQuery.data.value ?? []),
    period,
    semesterLabels,
    canReadAll,
    canReadEmployees,
    isLoading: computed(() => listQuery.isPending.value && canReadAny.value),
    isError: computed(
      () => listQuery.isError.value || period.query.isError.value,
    ),
    isFetching: computed(
      () => listQuery.isFetching.value || period.query.isFetching.value,
    ),
    isSaving: computed(() => saveMutation.isPending.value),
    refetch: () =>
      period.query.isError.value ? period.query.refetch() : listQuery.refetch(),
    saveTeachingAssignment,
    deleteTeachingAssignment,
  }
}
