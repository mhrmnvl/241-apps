import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { feeConfigsService } from '../../fee-configs/services/feeConfigsService'
import { fundsService } from '../../settings/services/fundsService'
import { referencesService } from '../../shared/services/referencesService'

export function useBillsReferences() {
  const { hasPermission } = useAuthSession()

  const canReadReferences = computed(() =>
    hasPermission('finance-reports.read'),
  )
  const canReadFeeConfigs = computed(
    () =>
      hasPermission('finance-fee-configs.read') ||
      hasPermission('finance-fee-configs.manage'),
  )

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  const feeTypesQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'types'],
    queryFn: () => feeConfigsService.listFeeTypes(),
    enabled: canReadFeeConfigs,
  })

  const feePackagesQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'packages'],
    queryFn: () => feeConfigsService.listFeePackages(),
    enabled: canReadFeeConfigs,
  })

  const academicYearsQuery = useQuery({
    queryKey: ['finance', 'references', 'academic-years'],
    queryFn: () => referencesService.listAcademicYears(),
    enabled: canReadReferences,
  })

  const semestersQuery = useQuery({
    queryKey: ['finance', 'references', 'semesters'],
    queryFn: () => referencesService.listSemesters(),
    enabled: canReadReferences,
  })

  const gradesQuery = useQuery({
    queryKey: ['finance', 'references', 'grades'],
    queryFn: () => referencesService.listGrades(),
    enabled: canReadReferences,
  })

  const classroomsQuery = useQuery({
    queryKey: ['finance', 'references', 'classrooms'],
    queryFn: () => referencesService.listClassrooms(),
    enabled: canReadReferences,
  })

  const studentsQuery = useQuery({
    queryKey: ['finance', 'references', 'students', 'all'],
    queryFn: () => referencesService.searchStudents({ limit: 1000 }),
    enabled: canReadReferences,
  })

  const applicantsQuery = useQuery({
    queryKey: ['finance', 'references', 'applicants', 'all'],
    queryFn: () => referencesService.searchApplicants({ limit: 1000 }),
    enabled: canReadReferences,
  })

  const studentGradeByUserId = computed(() => {
    const map = new Map<
      string,
      { gradeId: string | null; gradeName: string | null }
    >()
    for (const student of studentsQuery.data.value ?? []) {
      map.set(student.userId, {
        gradeId: student.gradeId ?? null,
        gradeName: student.gradeName ?? null,
      })
    }
    return map
  })

  const gradeNameByUserId = computed(() => {
    const map = new Map<string, string>()
    for (const [userId, info] of studentGradeByUserId.value.entries()) {
      if (info.gradeName) map.set(userId, info.gradeName)
    }
    return map
  })

  return {
    funds: computed(() => fundsQuery.data.value ?? []),
    feeTypes: computed(() => feeTypesQuery.data.value ?? []),
    feePackages: computed(() => feePackagesQuery.data.value ?? []),
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    semesters: computed(() => semestersQuery.data.value ?? []),
    grades: computed(() => gradesQuery.data.value ?? []),
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    students: computed(() => studentsQuery.data.value ?? []),
    applicants: computed(() => applicantsQuery.data.value ?? []),
    studentGradeByUserId,
    gradeNameByUserId,
  }
}
