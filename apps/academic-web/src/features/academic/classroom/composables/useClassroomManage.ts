import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import type { Ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useAcademicYears } from '@/features/academic/academic-year'
import { useGrades } from '@/features/academic/grade'
import { semesterApi } from '@/features/academic/semester'
import { employeeRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { classroomApi } from '../api/classroomApi'
import { toClassroomUpdatePayload } from '../schemas/classroomSchemas'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { StructureFormValues } from '../types'
import { CLASSROOMS_QUERY_KEY } from './useClassrooms'
import { useClassroomEnrollments } from './useClassroomEnrollments'
import { queryKeys } from '@/shared/queryKeys'

export function useClassroomManage(classroomId: Ref<string>) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const { academicYears } = useAcademicYears()
  const { grades } = useGrades()

  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canReadSemesters = computed(() => can('semesters.read'))
  const canReadEmployees = computed(() => can('employees.read'))

  const semestersQuery = useQuery({
    queryKey: queryKeys.semesters,
    queryFn: () => semesterApi.list(),
    enabled: canReadSemesters,
  })

  const activeSemester = computed(() => findActive(semestersQuery.data.value))
  const activeSemesterId = computed(() => activeSemester.value?.id ?? '')

  const classroomQuery = useQuery({
    queryKey: computed(() => [
      ...CLASSROOMS_QUERY_KEY,
      'detail',
      classroomId.value,
    ]),
    queryFn: () => classroomApi.getById(classroomId.value),
    enabled: computed(
      () => canReadClassrooms.value && Boolean(classroomId.value),
    ),
  })

  const classroomsQuery = useQuery({
    queryKey: [...CLASSROOMS_QUERY_KEY, 'all'],
    queryFn: () => classroomApi.list(),
    enabled: canReadClassrooms,
  })

  const supervisorsQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'classroom-supervisors',
      classroomId.value,
    ]),
    queryFn: () =>
      classroomApi.listSupervisors({ classroomId: classroomId.value }),
    enabled: computed(
      () => canReadClassrooms.value && Boolean(classroomId.value),
    ),
  })

  const structuresQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'classroom-structures',
      classroomId.value,
      activeSemesterId.value,
    ]),
    queryFn: () =>
      classroomApi.listStructures({
        classroomId: classroomId.value,
        semesterId: activeSemesterId.value,
      }),
    enabled: computed(
      () =>
        canReadClassrooms.value &&
        Boolean(classroomId.value) &&
        Boolean(activeSemesterId.value),
    ),
  })

  const employeesQuery = useQuery({
    queryKey: queryKeys.employeeEmployeesActive,
    queryFn: () => employeeRosterApi.list({ isActive: true }),
    enabled: canReadEmployees,
  })

  const enrollmentsState = useClassroomEnrollments(
    classroomId,
    activeSemesterId,
  )

  const currentAssignment = computed(() => {
    const id = classroomId.value
    const semId = activeSemesterId.value
    if (!id || !semId) return null
    return (
      supervisorsQuery.data.value?.find(
        (item) => item.classroomId === id && item.semesterId === semId,
      ) ?? null
    )
  })

  const classroomStructure = computed(
    () => structuresQuery.data.value?.[0] ?? null,
  )

  const classroomSupervisorLabel = computed(() => {
    const assignment = currentAssignment.value
    if (!assignment) return '-'
    const nested =
      assignment.employee?.user?.profile.name ?? assignment.employee?.nip
    if (nested) return nested
    const emp = employeesQuery.data.value?.find(
      (item) => item.id === assignment.employeeId,
    )
    return emp?.name ?? emp?.nip ?? '-'
  })

  const isSavingStructure = ref(false)
  const isSavingInfo = ref(false)

  async function saveStructure(values: StructureFormValues): Promise<boolean> {
    if (!classroomId.value || !activeSemesterId.value) return false
    isSavingStructure.value = true
    try {
      if (values.supervisorId && canReadEmployees.value) {
        const supPayload = {
          classroomId: classroomId.value,
          employeeId: values.supervisorId,
          semesterId: activeSemesterId.value,
        }
        if (currentAssignment.value) {
          await classroomApi.updateSupervisor(
            currentAssignment.value.id,
            supPayload,
          )
        } else {
          await classroomApi.createSupervisor(supPayload)
        }
      }

      const structPayload = {
        classroomId: classroomId.value,
        semesterId: activeSemesterId.value,
        presidentId: values.presidentId || null,
        vicePresidentId: values.vicePresidentId || null,
        secretaryId: values.secretaryId || null,
        treasurerId: values.treasurerId || null,
      }
      if (classroomStructure.value) {
        await classroomApi.updateStructure(
          classroomStructure.value.id,
          structPayload,
        )
      } else {
        await classroomApi.createStructure(structPayload)
      }

      toast.success('Struktur kelas berhasil disimpan.')
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: queryKeys.classroomSupervisors(classroomId.value),
        }),
        queryClient.invalidateQueries({
          queryKey: queryKeys.classroomStructures(classroomId.value),
        }),
      ])
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan struktur kelas.'))
      return false
    } finally {
      isSavingStructure.value = false
    }
  }

  async function updateClassroomInfo(values: ClassroomFormValues) {
    isSavingInfo.value = true
    try {
      await classroomApi.update(
        classroomId.value,
        toClassroomUpdatePayload(values),
      )
      toast.success('Kelas berhasil diperbarui.')
      await queryClient.invalidateQueries({ queryKey: CLASSROOMS_QUERY_KEY })
    } finally {
      isSavingInfo.value = false
    }
  }

  return {
    classroomQuery,
    academicYears,
    grades,
    activeSemester,
    activeSemesterId,
    currentClassroom: computed(() => classroomQuery.data.value ?? null),
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    employees: computed(() => employeesQuery.data.value ?? []),
    canReadEmployees,
    currentAssignment,
    classroomStructure,
    classroomSupervisorLabel,
    isSavingStructure,
    isSavingInfo,
    saveStructure,
    updateClassroomInfo,
    ...enrollmentsState,
  }
}
