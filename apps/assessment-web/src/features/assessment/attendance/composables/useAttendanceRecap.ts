import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import {
  buildGradeFilterOptions,
  classroomApi,
  filterClassroomsByGrade,
} from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { EVERY_GRADE } from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { attendanceApi } from '../api/attendanceApi'
import {
  computeClassPercentage,
  computeMonthDelta,
  mergeTrend,
} from '../logic/gateSuggestionMerge'
import { attendanceQueryKeys } from '../queryKeys'

export function useAttendanceRecap() {
  const { can } = useRoleGuard()
  const canSemesters = computed(() => can('semesters.read'))
  const canClassrooms = computed(() => can('classrooms.read'))
  const missingPermissions = computed(() => {
    const missing: string[] = []
    if (!canSemesters.value) missing.push('semesters.read')
    if (!canClassrooms.value) missing.push('classrooms.read')
    return missing
  })

  const now = new Date()
  const selectedSemesterId = ref('')
  const selectedGradeId = ref(EVERY_GRADE)
  const selectedClassroomId = ref('')
  const selectedMonth = ref(now.getMonth() + 1)
  const selectedYear = ref(now.getFullYear())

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

  const activeSemester = computed(
    () =>
      semesters.value.find((s) => s.id === selectedSemesterId.value) ?? null,
  )
  const semesterClassrooms = computed(() =>
    classrooms.value.filter(
      (c) =>
        !activeSemester.value ||
        c.academicYearId === activeSemester.value.academicYearId,
    ),
  )
  const gradeFilterOptions = computed<FilterOption[]>(() =>
    buildGradeFilterOptions(
      semesterClassrooms.value,
      new Set(semesterClassrooms.value.map((c) => c.id)),
    ),
  )
  const classroomFilterOptions = computed<FilterOption[]>(() =>
    filterClassroomsByGrade(
      semesterClassrooms.value,
      selectedGradeId.value,
      EVERY_GRADE,
    ).map((c) => ({ value: c.id, label: c.code ?? '-' })),
  )

  watch(classroomFilterOptions, (options) => {
    if (
      selectedClassroomId.value &&
      !options.some((o) => o.value === selectedClassroomId.value)
    ) {
      selectedClassroomId.value = ''
    }
  })

  const recapTargetIds = computed(() =>
    selectedClassroomId.value
      ? [selectedClassroomId.value]
      : classroomFilterOptions.value.map((c) => c.value),
  )
  const isFilterReady = computed(() =>
    Boolean(
      missingPermissions.value.length === 0 &&
      selectedSemesterId.value &&
      recapTargetIds.value.length > 0,
    ),
  )

  const recapQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.recap(
        selectedSemesterId.value,
        recapTargetIds.value,
        selectedMonth.value,
        selectedYear.value,
      ),
    ),
    queryFn: async () => {
      const results = await Promise.all(
        recapTargetIds.value.map((classroomId) =>
          attendanceApi.getRecap({
            classroomId,
            semesterId: selectedSemesterId.value,
            month: selectedMonth.value,
            year: selectedYear.value,
          }),
        ),
      )
      return results.flat()
    },
    enabled: isFilterReady,
  })

  const trendQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.trend(selectedSemesterId.value, recapTargetIds.value),
    ),
    queryFn: async () => {
      const results = await Promise.all(
        recapTargetIds.value.map((classroomId) =>
          attendanceApi.getMonthlyTrend({
            classroomId,
            semesterId: selectedSemesterId.value,
          }),
        ),
      )
      return mergeTrend(results)
    },
    enabled: isFilterReady,
  })

  const recapItems = computed(() => recapQuery.data.value ?? [])
  const trendData = computed(() => trendQuery.data.value ?? [])
  const classPercentage = computed(() =>
    computeClassPercentage(recapItems.value),
  )
  const monthDelta = computed(() =>
    computeMonthDelta(trendData.value, selectedMonth.value, selectedYear.value),
  )
  const lookupsLoading = computed(
    () =>
      (canSemesters.value && semestersQuery.isPending.value) ||
      (canClassrooms.value && classroomsQuery.isPending.value),
  )
  const recapLoading = computed(
    () =>
      lookupsLoading.value ||
      (isFilterReady.value && recapQuery.isPending.value),
  )

  return {
    failure: loadFailure(
      semestersQuery,
      classroomsQuery,
      recapQuery,
      trendQuery,
    ),
    missingPermissions,
    semesters,
    selectedSemesterId,
    selectedGradeId,
    selectedClassroomId,
    selectedMonth,
    selectedYear,
    gradeFilterOptions,
    classroomFilterOptions,
    isFilterReady,
    lookupsLoading,
    recapItems,
    recapLoading,
    trendData,
    classPercentage,
    monthDelta,
  }
}
