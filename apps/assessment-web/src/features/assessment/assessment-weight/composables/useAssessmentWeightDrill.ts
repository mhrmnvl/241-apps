import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useAssessmentContext } from '@/features/assessment/assessment-item'
import { gradeIdOf, gradeLabelOf } from '@/features/lookup/classroom'
import { assessmentWeightApi } from '../api/assessmentWeightApi'
import type {
  GradeWeightRow,
  SubjectWeightRow,
} from '../components/weightColumns'
import { toPartWeights, type PartWeights } from '../types'
import {
  buildClassroomWeightRows,
  buildGradeWeightRows,
  buildSubjectWeightRows,
} from './weightRowBuilders'

export function useAssessmentWeightDrill() {
  const route = useRoute()
  const router = useRouter()
  const context = useAssessmentContext()
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const weightsLoading = ref(false)
  const weightsByAssignment = ref<Record<string, PartWeights | null>>({})

  const queryValue = (name: string): string | null => {
    const raw = route.query[name]
    const value = Array.isArray(raw) ? raw[0] : raw
    return typeof value === 'string' && value !== '' ? value : null
  }

  const activeSubjectId = computed(() => queryValue('subject'))
  const activeGradeId = computed(() =>
    activeSubjectId.value ? queryValue('grade') : null,
  )
  const level = computed<'subject' | 'grade' | 'classroom'>(() => {
    if (activeGradeId.value) return 'classroom'
    if (activeSubjectId.value) return 'grade'
    return 'subject'
  })

  const subjectById = computed(
    () => new Map(context.subjects.value.map((s) => [s.id, s.name])),
  )
  const classroomObjectById = computed(
    () => new Map(context.classrooms.value.map((c) => [c.id, c])),
  )
  const keyword = computed(() => search.value.trim().toLocaleLowerCase('id'))

  const subjectAssignments = computed(() =>
    activeSubjectId.value
      ? context.assignments.value.filter(
          (a) => a.subjectId === activeSubjectId.value,
        )
      : context.assignments.value,
  )
  const gradeAssignments = computed(() =>
    activeGradeId.value
      ? subjectAssignments.value.filter(
          (a) =>
            gradeIdOf(classroomObjectById.value.get(a.classroomId)) ===
            activeGradeId.value,
        )
      : subjectAssignments.value,
  )

  const subjectName = computed(() =>
    activeSubjectId.value
      ? (subjectById.value.get(activeSubjectId.value) ?? 'Mata Pelajaran')
      : '',
  )
  const gradeName = computed(() => {
    if (!activeGradeId.value) return ''
    const first = classroomObjectById.value.get(
      gradeAssignments.value[0]?.classroomId ?? '',
    )
    const match = context.classrooms.value.find(
      (c) => gradeIdOf(c) === activeGradeId.value,
    )
    return gradeLabelOf(first ?? match)
  })

  const subjectRows = computed(() =>
    buildSubjectWeightRows(
      context.assignments.value,
      classroomObjectById.value,
      subjectById.value,
      keyword.value,
    ),
  )
  const gradeRows = computed(() =>
    buildGradeWeightRows(
      subjectAssignments.value,
      classroomObjectById.value,
      keyword.value,
    ),
  )
  const classroomRows = computed(() =>
    buildClassroomWeightRows(
      gradeAssignments.value,
      classroomObjectById.value,
      subjectById.value,
      weightsByAssignment.value,
      keyword.value,
    ),
  )

  async function loadWeightFor(assignmentId: string): Promise<PartWeights> {
    return toPartWeights(await assessmentWeightApi.getWeights(assignmentId))
  }

  async function ensureWeightsLoaded() {
    if (level.value !== 'classroom') return
    const missing = classroomRows.value
      .map((row) => row.id)
      .filter((id) => !(id in weightsByAssignment.value))
    if (missing.length === 0) return
    weightsLoading.value = true
    try {
      const entries = await Promise.all(
        missing.map(async (id) => {
          try {
            return [id, await loadWeightFor(id)] as const
          } catch {
            return [id, null] as const
          }
        }),
      )
      if (entries.some(([, weights]) => weights === null)) {
        toast.error('Bobot sebagian kelas gagal dimuat. Muat ulang halaman.')
      }
      weightsByAssignment.value = {
        ...weightsByAssignment.value,
        ...Object.fromEntries(entries),
      }
    } finally {
      weightsLoading.value = false
    }
  }

  async function refreshAssignment(assignmentId: string) {
    try {
      const next = await loadWeightFor(assignmentId)
      weightsByAssignment.value = {
        ...weightsByAssignment.value,
        [assignmentId]: next,
      }
    } catch {
      const copy = { ...weightsByAssignment.value }
      delete copy[assignmentId]
      weightsByAssignment.value = copy
    }
  }

  const openSubject = (row: SubjectWeightRow) =>
    void router.push({ query: { subject: row.id } })
  const openGrade = (row: GradeWeightRow) => {
    if (!activeSubjectId.value) return
    void router.push({
      query: { subject: activeSubjectId.value, grade: row.id },
    })
  }
  const goBack = () => {
    if (level.value === 'classroom' && activeSubjectId.value) {
      void router.push({ query: { subject: activeSubjectId.value } })
      return
    }
    void router.push({ query: {} })
  }

  watch([search, level, context.selectedSemesterId], () => {
    page.value = 1
  })
  watch([classroomRows, level], () => void ensureWeightsLoaded(), {
    immediate: true,
  })
  watch(level, () => {
    search.value = ''
  })

  return {
    ...context,
    search,
    page,
    pageSize,
    level,
    subjectName,
    gradeName,
    subjectRows,
    gradeRows,
    classroomRows,
    weightsLoading,
    openSubject,
    openGrade,
    goBack,
    refreshAssignment,
  }
}
