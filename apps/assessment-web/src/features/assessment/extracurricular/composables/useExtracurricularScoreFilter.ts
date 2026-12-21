import { computed, ref, watch, type Ref } from 'vue'
import type { ExtracurricularScore } from '../types'

export const EXTRA_ALL_VALUE = 'ALL'

export function useExtracurricularScoreFilter(
  extracurricularId: Ref<string>,
  members: Ref<ExtracurricularScore[]>,
) {
  const selectedGrade = ref<string>(EXTRA_ALL_VALUE)
  const selectedClassroom = ref<string>(EXTRA_ALL_VALUE)
  const search = ref('')

  watch(extracurricularId, () => {
    selectedGrade.value = EXTRA_ALL_VALUE
    selectedClassroom.value = EXTRA_ALL_VALUE
    search.value = ''
  })

  const gradeOptions = computed(() => {
    const set = new Set<string>()
    for (const m of members.value) {
      const g = m.gradeName?.trim()
      if (g) set.add(g)
    }
    return Array.from(set).sort((a, b) =>
      a.localeCompare(b, 'id', { numeric: true }),
    )
  })

  const classroomOptions = computed(() => {
    const set = new Set<string>()
    for (const m of members.value) {
      if (
        selectedGrade.value !== EXTRA_ALL_VALUE &&
        m.gradeName?.trim() !== selectedGrade.value
      ) {
        continue
      }
      const c = m.classroomCode?.trim()
      if (c) set.add(c)
    }
    return Array.from(set).sort((a, b) =>
      a.localeCompare(b, 'id', { numeric: true }),
    )
  })

  watch(selectedGrade, () => {
    if (
      selectedClassroom.value !== EXTRA_ALL_VALUE &&
      !classroomOptions.value.includes(selectedClassroom.value)
    ) {
      selectedClassroom.value = EXTRA_ALL_VALUE
    }
  })

  const filteredMembers = computed(() => {
    const keyword = search.value.trim().toLowerCase()
    return [...members.value]
      .filter((m) => {
        if (
          selectedGrade.value !== EXTRA_ALL_VALUE &&
          m.gradeName?.trim() !== selectedGrade.value
        ) {
          return false
        }
        if (
          selectedClassroom.value !== EXTRA_ALL_VALUE &&
          m.classroomCode?.trim() !== selectedClassroom.value
        ) {
          return false
        }
        if (!keyword) return true
        return `${m.studentName ?? ''} ${m.studentNis ?? ''} ${m.classroomCode ?? ''}`
          .toLowerCase()
          .includes(keyword)
      })
      .sort((left, right) => {
        const clsCmp = (left.classroomCode ?? '').localeCompare(
          right.classroomCode ?? '',
          'id',
          { numeric: true },
        )
        if (clsCmp !== 0) return clsCmp
        return (left.studentName ?? '').localeCompare(
          right.studentName ?? '',
          'id',
        )
      })
  })

  return {
    selectedGrade,
    selectedClassroom,
    search,
    gradeOptions,
    classroomOptions,
    filteredMembers,
  }
}
