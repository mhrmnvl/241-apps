import { computed, ref, watch, type Ref } from 'vue'
import type {
  SchoolAcademicExtracurricular,
  SchoolAcademicGrade,
  SchoolAcademicSnapshot,
} from '../types'
import { subjectGroupLabel } from '../utils/subjectGroupLabel'

export function useCurriculumFilter(
  academic: Ref<SchoolAcademicSnapshot | null | undefined>,
) {
  const keyword = ref('')
  const activeTabId = ref('')
  const userSelectedTab = ref(false)

  const sortedGrades = computed<SchoolAcademicGrade[]>(() => {
    if (!academic.value) return []
    return [...academic.value.grades].sort((a, b) => a.level - b.level)
  })

  const tabs = computed(() => [
    ...sortedGrades.value.map((grade) => ({ id: grade.id, label: grade.name })),
    { id: 'ekstrakurikuler', label: 'Ekstrakurikuler' },
  ])

  function selectTab(id: string) {
    userSelectedTab.value = true
    activeTabId.value = id
  }

  watch(
    sortedGrades,
    (grades) => {
      const first = grades[0]
      if (!first) {
        activeTabId.value = 'ekstrakurikuler'
        return
      }
      if (!userSelectedTab.value) {
        activeTabId.value = first.id
        return
      }
      const stillExists =
        activeTabId.value === 'ekstrakurikuler' ||
        grades.some((grade) => grade.id === activeTabId.value)
      if (!stillExists) {
        activeTabId.value = first.id
      }
    },
    { immediate: true },
  )

  const normalizedKeyword = computed(() => keyword.value.trim().toLowerCase())

  const activeGrade = computed<SchoolAcademicGrade | null>(() => {
    if (activeTabId.value === 'ekstrakurikuler') return null
    return (
      sortedGrades.value.find((grade) => grade.id === activeTabId.value) ?? null
    )
  })

  const filteredSubjectGroups = computed(() => {
    if (!activeGrade.value) return []
    const needle = normalizedKeyword.value
    return activeGrade.value.subjectGroups
      .map((group) => {
        const label = subjectGroupLabel(group)
        if (!needle) return { label, subjects: group.subjects }
        const groupMatches = label.toLowerCase().includes(needle)
        const subjects = groupMatches
          ? group.subjects
          : group.subjects.filter((subject) =>
              `${subject.name} ${subject.code ?? ''}`
                .toLowerCase()
                .includes(needle),
            )
        return { label, subjects }
      })
      .filter((group) => group.subjects.length > 0)
  })

  const filteredExtracurriculars = computed<SchoolAcademicExtracurricular[]>(
    () => {
      const extras = academic.value?.extracurriculars ?? []
      const needle = normalizedKeyword.value
      if (!needle) return extras
      return extras.filter((item) =>
        `${item.name} ${item.description ?? ''}`.toLowerCase().includes(needle),
      )
    },
  )

  const hasData = computed(
    () =>
      Boolean(academic.value) &&
      ((academic.value?.grades.length ?? 0) > 0 ||
        (academic.value?.extracurriculars.length ?? 0) > 0),
  )

  return {
    keyword,
    activeTabId,
    tabs,
    selectTab,
    activeGrade,
    filteredSubjectGroups,
    filteredExtracurriculars,
    hasData,
  }
}
