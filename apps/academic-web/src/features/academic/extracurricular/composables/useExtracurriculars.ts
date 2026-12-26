import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { semesterApi } from '@/features/academic/semester'
import { employeeRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { extracurricularApi } from '../api/extracurricularApi'
import { queryKeys } from '@/shared/queryKeys'

const KEY = ['academic', 'extracurriculars'] as const

export function useExtracurriculars() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadSemesters = computed(() => can('semesters.read'))
  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canReadEmployees = computed(() => can('employees.read'))
  const canReadEnrollments = computed(() => can('enrollments.read'))
  const canManage = computed(() => can('extracurriculars.manage'))
  const canManageMembers = computed(
    () =>
      can('extracurriculars.manage') || can('extracurricular-members.manage'),
  )

  const semesterId = ref('')

  const semestersQuery = useQuery({
    queryKey: queryKeys.semestersAll,
    queryFn: () => semesterApi.list(),
    enabled: canReadSemesters,
  })

  watch(
    () => semestersQuery.data.value,
    (list) => {
      if (semesterId.value || !list?.length) return
      const current = findActive(list)
      if (current) semesterId.value = current.id
    },
    { immediate: true },
  )

  const classroomsQuery = useQuery({
    queryKey: queryKeys.classroomsAll,
    queryFn: () => classroomApi.list(),
    enabled: canReadClassrooms,
  })

  const employeesQuery = useQuery({
    queryKey: queryKeys.rosterEmployeesAll,
    queryFn: async () => {
      const list = await employeeRosterApi.list()
      return [...list].sort((a, b) =>
        (a.name ?? '').localeCompare(b.name ?? '', 'id'),
      )
    },
    enabled: canReadEmployees,
  })

  const listQuery = useQuery({
    queryKey: computed(() => [...KEY, semesterId.value]),
    queryFn: () => extracurricularApi.list(semesterId.value),
    enabled: computed(() => Boolean(semesterId.value)),
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => extracurricularApi.remove(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  const semesters = computed(() => semestersQuery.data.value ?? [])
  const semesterClassrooms = computed(() => {
    const yearId = semesters.value.find(
      (s) => s.id === semesterId.value,
    )?.academicYearId
    return (classroomsQuery.data.value ?? [])
      .filter((c) => !yearId || c.academicYearId === yearId)
      .sort((a, b) => a.code.localeCompare(b.code, 'id', { numeric: true }))
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: KEY })
  }

  return {
    semesterId,
    semesters,
    semesterClassrooms,
    employees: computed(() => employeesQuery.data.value ?? []),
    items: computed(() => listQuery.data.value ?? []),
    isLoading: computed(() => listQuery.isLoading.value),
    isError: computed(
      () => semestersQuery.isError.value || listQuery.isError.value,
    ),
    isFetching: computed(
      () => semestersQuery.isFetching.value || listQuery.isFetching.value,
    ),
    refetch: () =>
      semestersQuery.isError.value
        ? semestersQuery.refetch()
        : listQuery.refetch(),
    canReadSemesters,
    canReadEmployees,
    canReadEnrollments,
    canManage,
    canManageMembers,
    deleteExtracurricular: deleteMutation.mutateAsync,
    invalidate,
  }
}
