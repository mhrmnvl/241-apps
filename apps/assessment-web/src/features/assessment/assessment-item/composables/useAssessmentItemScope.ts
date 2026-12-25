import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type ComputedRef } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { reconcileFilter } from '@/features/lookup'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
  EVERY_SUBJECT,
} from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { fetchItemsForAssignments } from '../api/assessmentItemApi'
import type { AssessmentCategory } from '../constants/category'
import { assessmentItemQueryKeys } from '../queryKeys'
import {
  buildScopeOptions,
  filterAndSortAssessmentItems,
  filterMatchingAssignments,
  resolveAssessmentWaitingMessage,
} from './itemFilterOptions'
import { useAssessmentContext } from './useAssessmentContext'

export function useAssessmentItemScope(
  category: ComputedRef<AssessmentCategory | undefined>,
) {
  const queryClient = useQueryClient()
  const context = useAssessmentContext()
  const selectedGradeId = ref<string>(EVERY_GRADE)
  const taskClassroomId = ref<string>(EVERY_CLASSROOM)
  const taskSubjectId = ref<string>(EVERY_SUBJECT)
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const subjectById = computed(
    () => new Map(context.subjects.value.map((s) => [s.id, s.name])),
  )
  const classroomById = computed(
    () =>
      new Map(
        context.classrooms.value.map((c) => [c.id, c.code ?? c.name ?? '-']),
      ),
  )

  const options = computed(() =>
    buildScopeOptions(
      context.assignments.value,
      context.classrooms.value,
      context.subjects.value,
      selectedGradeId.value,
      taskClassroomId.value,
    ),
  )
  const gradeFilterOptions = computed(() => options.value.gradeOptions)
  const classroomFilterOptions = computed(() => options.value.classroomOptions)
  const subjectFilterOptions = computed(() => options.value.subjectOptions)
  const hasGradeChoice = computed(() => gradeFilterOptions.value.length > 1)
  const hasClassroomChoice = computed(
    () => classroomFilterOptions.value.length > 1,
  )
  const hasSubjectChoice = computed(() => subjectFilterOptions.value.length > 1)

  const semesterModel = computed({
    get: () => context.selectedSemesterId.value ?? '',
    set: (v: string) => {
      context.selectedSemesterId.value = v || null
    },
  })
  const gradeModel = computed({
    get: () =>
      selectedGradeId.value === EVERY_GRADE ? '' : selectedGradeId.value,
    set: (v: string) => {
      selectedGradeId.value = v || EVERY_GRADE
    },
  })
  const classroomModel = computed({
    get: () =>
      taskClassroomId.value === EVERY_CLASSROOM ? '' : taskClassroomId.value,
    set: (v: string) => {
      taskClassroomId.value = v || EVERY_CLASSROOM
    },
  })
  const subjectModel = computed({
    get: () =>
      taskSubjectId.value === EVERY_SUBJECT ? '' : taskSubjectId.value,
    set: (v: string) => {
      taskSubjectId.value = v || EVERY_SUBJECT
    },
  })

  const matchingAssignments = computed(() =>
    filterMatchingAssignments(
      context.assignments.value,
      context.classrooms.value,
      selectedGradeId.value,
      taskClassroomId.value,
      taskSubjectId.value,
    ),
  )
  const isSelectionComplete = computed(
    () =>
      selectedGradeId.value !== EVERY_GRADE &&
      taskClassroomId.value !== EVERY_CLASSROOM &&
      taskSubjectId.value !== EVERY_SUBJECT,
  )
  const matchingIds = computed(() =>
    matchingAssignments.value.map((a) => a.id).sort(),
  )

  const itemsQuery = useQuery({
    queryKey: computed(() => assessmentItemQueryKeys.list(matchingIds.value)),
    queryFn: () => fetchItemsForAssignments(matchingIds.value),
    enabled: computed(
      () =>
        Boolean(context.selectedSemesterId.value) &&
        isSelectionComplete.value &&
        matchingIds.value.length > 0,
    ),
  })

  const waitingFor = computed(() =>
    resolveAssessmentWaitingMessage({
      relatedLoading: context.relatedLoading.value,
      selectedSemesterId: context.selectedSemesterId.value,
      semestersCount: context.semesters.value.length,
      assignmentsCount: context.assignments.value.length,
      isSelectionComplete: isSelectionComplete.value,
      matchingCount: matchingAssignments.value.length,
    }),
  )

  const filteredItems = computed(() => {
    if (waitingFor.value) return []
    return filterAndSortAssessmentItems({
      items: itemsQuery.data.value ?? [],
      category: category.value,
      search: search.value,
      assignments: context.assignments.value,
      subjectById: subjectById.value,
      classroomById: classroomById.value,
    })
  })

  const activeFiltersCount = computed(() => {
    let count = 0
    if (hasGradeChoice.value && selectedGradeId.value !== EVERY_GRADE)
      count += 1
    if (hasClassroomChoice.value && taskClassroomId.value !== EVERY_CLASSROOM)
      count += 1
    if (hasSubjectChoice.value && taskSubjectId.value !== EVERY_SUBJECT)
      count += 1
    return count
  })

  watch(
    gradeFilterOptions,
    (o) => reconcileFilter(selectedGradeId, o, EVERY_GRADE),
    { immediate: true },
  )
  watch(
    classroomFilterOptions,
    (o) => reconcileFilter(taskClassroomId, o, EVERY_CLASSROOM),
    { immediate: true },
  )
  watch(
    subjectFilterOptions,
    (o) => reconcileFilter(taskSubjectId, o, EVERY_SUBJECT),
    { immediate: true },
  )
  watch(
    [
      search,
      selectedGradeId,
      taskClassroomId,
      taskSubjectId,
      context.selectedSemesterId,
      category,
    ],
    () => {
      page.value = 1
    },
    { flush: 'sync' },
  )

  function resetFilters() {
    if (hasGradeChoice.value) selectedGradeId.value = EVERY_GRADE
    if (hasClassroomChoice.value) taskClassroomId.value = EVERY_CLASSROOM
    if (hasSubjectChoice.value) taskSubjectId.value = EVERY_SUBJECT
  }

  const refreshItems = () =>
    queryClient.invalidateQueries({ queryKey: assessmentItemQueryKeys.all })

  return {
    ...context,
    failure: loadFailure(context.failure, itemsQuery),
    selectedGradeId,
    taskClassroomId,
    taskSubjectId,
    semesterModel,
    gradeModel,
    classroomModel,
    subjectModel,
    search,
    page,
    pageSize,
    gradeFilterOptions,
    classroomFilterOptions,
    subjectFilterOptions,
    hasGradeChoice,
    hasClassroomChoice,
    hasSubjectChoice,
    waitingFor,
    filteredItems,
    activeFiltersCount,
    itemsLoading: itemsQuery.isLoading,
    resetFilters,
    refreshItems,
  }
}
