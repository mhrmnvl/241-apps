import { semesterOfYear } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import type { Ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useAcademicYears } from '@/features/academic/academic-year'
import { useGrades } from '@/features/academic/grade'
import { usePeriodSemesters } from '@/features/academic/shared/useAcademicPeriod'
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
  const canReadEmployees = computed(() => can('employees.read'))

  const {
    semesters,
    query: semestersQuery,
    canRead: canReadSemesters,
  } = usePeriodSemesters()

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

  const classroom = computed(() => classroomQuery.data.value ?? null)
  const semester = computed(() =>
    semesterOfYear(semesters.value, classroom.value?.academicYearId ?? ''),
  )
  const semesterId = computed(() => semester.value?.id ?? '')
  const period = computed(() => ({
    classroomId: classroomId.value,
    semesterId: semesterId.value,
  }))
  const hasPeriod = computed(
    () => canReadClassrooms.value && !!classroomId.value && !!semesterId.value,
  )
  const canPlace = computed(
    () => hasPeriod.value && classroom.value?.academicYear.isActive === true,
  )
  const classroomsQuery = useQuery({
    queryKey: queryKeys.classroomsAll,
    queryFn: () => classroomApi.list(),
    enabled: computed(() => canPlace.value && can('enrollments.update')),
  })
  const supervisorsQuery = useQuery({
    queryKey: computed(() => [
      ...queryKeys.classroomSupervisors(classroomId.value),
      semesterId.value,
    ]),
    queryFn: () => classroomApi.listSupervisors(period.value),
    enabled: hasPeriod,
  })
  const structuresQuery = useQuery({
    queryKey: computed(() => [
      ...queryKeys.classroomStructures(classroomId.value),
      semesterId.value,
    ]),
    queryFn: () => classroomApi.listStructures(period.value),
    enabled: hasPeriod,
  })

  const employeesQuery = useQuery({
    queryKey: queryKeys.employeeEmployeesActive,
    queryFn: () => employeeRosterApi.list({ isActive: true }),
    enabled: canReadEmployees,
  })

  const enrollmentsState = useClassroomEnrollments(
    classroomId,
    semesterId,
    canPlace,
  )
  const currentAssignment = computed(
    () => supervisorsQuery.data.value?.[0] ?? null,
  )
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
    if (!hasPeriod.value || isSavingStructure.value) return false
    const scope = period.value
    const structure = classroomStructure.value
    isSavingStructure.value = true
    try {
      if (values.supervisorId && canReadEmployees.value) {
        const supPayload = {
          ...scope,
          employeeId: values.supervisorId,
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
        ...scope,
        presidentId: values.presidentId || null,
        vicePresidentId: values.vicePresidentId || null,
        secretaryId: values.secretaryId || null,
        treasurerId: values.treasurerId || null,
      }
      if (structure) {
        await classroomApi.updateStructure(structure.id, structPayload)
      } else {
        await classroomApi.createStructure(structPayload)
      }

      toast.success('Struktur kelas berhasil disimpan.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan struktur kelas.'))
      return false
    } finally {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: queryKeys.classroomSupervisors(scope.classroomId),
        }),
        queryClient.invalidateQueries({
          queryKey: queryKeys.classroomStructures(scope.classroomId),
        }),
        queryClient.invalidateQueries({ queryKey: CLASSROOMS_QUERY_KEY }),
      ])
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
    semester,
    canPlace,
    semestersQuery,
    missingSemester: computed(
      () =>
        canReadSemesters.value &&
        semestersQuery.isSuccess.value &&
        !!classroom.value &&
        !semester.value,
    ),
    rolesReady: computed(
      () =>
        hasPeriod.value &&
        supervisorsQuery.isSuccess.value &&
        structuresQuery.isSuccess.value,
    ),
    currentClassroom: classroom,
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
