import { computed, ref, watch, type ComputedRef } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { reconcileFilter } from '@/features/lookup'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
  EVERY_SUBJECT,
} from '@/features/lookup/teaching-assignment'
import { fetchItemsForAssignments } from '../api/assessmentItemApi'
import {
  compareAssessmentItems,
  isTypeInCategory,
  type AssessmentCategory,
} from '../constants/category'
import { assessmentItemQueryKeys } from '../queryKeys'
import type { AssessmentItem } from '../types'
import {
  buildScopeOptions,
  filterMatchingAssignments,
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
  const pageSize = ref(25)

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

  const waitingFor = computed(() => {
    if (context.relatedLoading.value) return null
    if (!context.selectedSemesterId.value) {
      return context.semesters.value.length === 0
        ? 'Belum ada semester aktif. Aktifkan satu lewat menu Periode Akademik.'
        : 'Pilih tahun ajaran dan semester terlebih dahulu.'
    }
    if (context.assignments.value.length === 0) {
      return 'Tidak ada jadwal mengajar pada semester yang dipilih.'
    }
    if (!isSelectionComplete.value) {
      return 'Pilih tingkat, kelas, dan mata pelajaran terlebih dahulu.'
    }
    if (matchingAssignments.value.length === 0) {
      return 'Tidak ada jadwal mengajar pada semester atau filter yang dipilih.'
    }
    return null
  })

  const subjectName = (item: AssessmentItem): string => {
    const ta = context.assignments.value.find(
      (a) => a.id === item.teachingAssignmentId,
    )
    return (
      item.teachingAssignment?.subject?.name ??
      (ta ? subjectById.value.get(ta.subjectId) : undefined) ??
      '-'
    )
  }
  const classroomName = (item: AssessmentItem): string => {
    const ta = context.assignments.value.find(
      (a) => a.id === item.teachingAssignmentId,
    )
    return (
      item.teachingAssignment?.classroom?.code ??
      item.teachingAssignment?.classroom?.name ??
      (ta ? classroomById.value.get(ta.classroomId) : undefined) ??
      '-'
    )
  }

  const filteredItems = computed(() => {
    if (waitingFor.value) return []
    const byCategory = (itemsQuery.data.value ?? []).filter((item) =>
      isTypeInCategory(item.type, category.value),
    )
    const keyword = search.value.trim().toLocaleLowerCase('id')
    const matched = keyword
      ? byCategory.filter(
          (item) =>
            item.name.toLocaleLowerCase('id').includes(keyword) ||
            subjectName(item).toLocaleLowerCase('id').includes(keyword) ||
            classroomName(item).toLocaleLowerCase('id').includes(keyword),
        )
      : byCategory
    return [...matched].sort(
      (left, right) =>
        (right.assessmentDate ?? '').localeCompare(left.assessmentDate ?? '') ||
        compareAssessmentItems(left, right, subjectName, classroomName),
    )
  })

  const activeFiltersCount = computed(() => {
    let count = 0
    if (hasGradeChoice.value && selectedGradeId.value !== EVERY_GRADE) count += 1
    if (hasClassroomChoice.value && taskClassroomId.value !== EVERY_CLASSROOM)
      count += 1
    if (hasSubjectChoice.value && taskSubjectId.value !== EVERY_SUBJECT)
      count += 1
    return count
  })

  watch(gradeFilterOptions, (o) => reconcileFilter(selectedGradeId, o, EVERY_GRADE), { immediate: true })
  watch(classroomFilterOptions, (o) => reconcileFilter(taskClassroomId, o, EVERY_CLASSROOM), { immediate: true })
  watch(subjectFilterOptions, (o) => reconcileFilter(taskSubjectId, o, EVERY_SUBJECT), { immediate: true })
  watch([search, selectedGradeId, taskClassroomId, taskSubjectId, context.selectedSemesterId, category], () => { page.value = 1 }, { flush: 'sync' })

  function resetFilters() {
    if (hasGradeChoice.value) selectedGradeId.value = EVERY_GRADE
    if (hasClassroomChoice.value) taskClassroomId.value = EVERY_CLASSROOM
    if (hasSubjectChoice.value) taskSubjectId.value = EVERY_SUBJECT
  }

  const refreshItems = () =>
    queryClient.invalidateQueries({ queryKey: assessmentItemQueryKeys.all })

  return {
    ...context,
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
