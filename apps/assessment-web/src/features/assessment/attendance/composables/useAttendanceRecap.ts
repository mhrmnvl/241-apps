import {
  currentMonthWib,
  currentYearWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import {
  buildGradeFilterOptions,
  filterClassroomsByGrade,
  toScopedClassrooms,
} from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { EVERY_GRADE } from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { attendanceApi } from '../api/attendanceApi'
import { computeMonthDelta } from '../logic/gateSuggestionMerge'
import { attendanceQueryKeys } from '../queryKeys'

export function useAttendanceRecap() {
  const { can } = useRoleGuard()
  const canSemesters = computed(() => can('semesters.read'))
  const missingPermissions = computed(() => {
    const missing: string[] = []
    if (!canSemesters.value) missing.push('semesters.read')
    return missing
  })

  const selectedSemesterId = ref('')
  const selectedGradeId = ref(EVERY_GRADE)
  const selectedClassroomId = ref('')
  const selectedMonth = ref(currentMonthWib())
  const selectedYear = ref(currentYearWib())

  const hasRequiredLookups = computed(
    () => missingPermissions.value.length === 0,
  )

  const semestersQuery = useQuery({
    queryKey: attendanceQueryKeys.lookupsSemesters,
    queryFn: () => semesterApi.listAll(),
    enabled: hasRequiredLookups,
  })
  const classroomsQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.classrooms(selectedSemesterId.value),
    ),
    queryFn: () => attendanceApi.listClassrooms(selectedSemesterId.value),
    enabled: computed(
      () => hasRequiredLookups.value && Boolean(selectedSemesterId.value),
    ),
  })

  const semesters = computed(() => semestersQuery.data.value ?? [])
  const classrooms = computed(() =>
    toScopedClassrooms(classroomsQuery.data.value ?? []),
  )

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || selectedSemesterId.value) return
      const active = findActive(list)
      if (active) selectedSemesterId.value = active.id
    },
    { immediate: true },
  )

  const gradeFilterOptions = computed<FilterOption[]>(() =>
    buildGradeFilterOptions(
      classrooms.value,
      new Set(classrooms.value.map((c) => c.id)),
    ),
  )
  const classroomFilterOptions = computed<FilterOption[]>(() =>
    filterClassroomsByGrade(
      classrooms.value,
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
    queryFn: () =>
      attendanceApi.getRecap({
        classroomIds: recapTargetIds.value.join(','),
        semesterId: selectedSemesterId.value,
        month: selectedMonth.value,
        year: selectedYear.value,
      }),
    enabled: isFilterReady,
  })

  const trendQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.trend(selectedSemesterId.value, recapTargetIds.value),
    ),
    queryFn: () =>
      attendanceApi.getMonthlyTrend({
        classroomIds: recapTargetIds.value.join(','),
        semesterId: selectedSemesterId.value,
      }),
    enabled: isFilterReady,
  })

  const recapItems = computed(() => recapQuery.data.value?.students ?? [])
  const trendData = computed(() => trendQuery.data.value ?? [])
  const classPercentage = computed(
    () => recapQuery.data.value?.classPercentage ?? 0,
  )
  const monthDelta = computed(() =>
    computeMonthDelta(trendData.value, selectedMonth.value, selectedYear.value),
  )
  const lookupsLoading = computed(
    () =>
      (canSemesters.value && semestersQuery.isPending.value) ||
      (Boolean(selectedSemesterId.value) && classroomsQuery.isPending.value),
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
