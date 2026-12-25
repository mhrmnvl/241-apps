import { computed, ref, watch, type Ref } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { useSemestersQuery } from '@/features/lookup/semester'
import { loadAssignments } from '@/features/lookup/teaching-assignment'
import { rdmKeys } from '../queryKeys'

function pickOption(target: Ref<string>, options: { value: string }[]) {
  if (options.length === 1 && options[0]) {
    target.value = options[0].value
  } else if (!options.some((option) => option.value === target.value)) {
    target.value = ''
  }
}

export function useScoreExport() {
  const semesterId = ref('')
  const gradeId = ref('')
  const classroomId = ref('')
  const subjectId = ref('')

  const semestersQuery = useSemestersQuery()
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || semesterId.value) return
      const active = findActive(list)
      if (active) semesterId.value = active.id
    },
    { immediate: true },
  )

  const assignmentsQuery = useQuery({
    queryKey: computed(() => rdmKeys.exportAssignments(semesterId.value)),
    queryFn: () => loadAssignments({ semesterId: semesterId.value }),
    enabled: computed(() => semesterId.value.length > 0),
  })

  const assignments = computed(() => assignmentsQuery.data.value?.rows ?? [])
  const loading = computed(
    () => semesterId.value.length > 0 && assignmentsQuery.isPending.value,
  )

  const records = computed(() =>
    assignments.value.map((assignment) => ({
      assignment,
      subjectName: assignment.subject?.name ?? '-',
      gradeId: assignment.classroom?.gradeId ?? '-',
      gradeName: gradeText(assignment.classroom?.grade?.name),
      gradeLevel: assignment.classroom?.grade?.level ?? 0,
      classroomName:
        assignment.classroom?.code ?? assignment.classroom?.name ?? '-',
    })),
  )

  const gradeOptions = computed(() => {
    const seen = new Map<string, { label: string; level: number }>()
    for (const r of records.value) {
      if (!seen.has(r.gradeId)) {
        seen.set(r.gradeId, { label: r.gradeName, level: r.gradeLevel })
      }
    }
    return [...seen.entries()]
      .sort(([, a], [, b]) => a.level - b.level)
      .map(([value, g]) => ({ value, label: g.label }))
  })

  const classroomOptions = computed(() => {
    const seen = new Map<string, string>()
    for (const r of records.value) {
      if (r.gradeId === gradeId.value) {
        seen.set(r.assignment.classroomId, r.classroomName)
      }
    }
    return [...seen.entries()]
      .sort(([, a], [, b]) => a.localeCompare(b, 'id', { numeric: true }))
      .map(([value, label]) => ({ value, label }))
  })

  const subjectOptions = computed(() => {
    const seen = new Map<string, string>()
    for (const r of records.value) {
      if (
        r.gradeId === gradeId.value &&
        r.assignment.classroomId === classroomId.value
      ) {
        seen.set(r.assignment.subjectId, r.subjectName)
      }
    }
    return [...seen.entries()]
      .sort(([, a], [, b]) => a.localeCompare(b, 'id', { numeric: true }))
      .map(([value, label]) => ({ value, label }))
  })

  const selected = computed(() =>
    records.value.find(
      (r) =>
        r.gradeId === gradeId.value &&
        r.assignment.classroomId === classroomId.value &&
        r.assignment.subjectId === subjectId.value,
    ),
  )

  const hint = computed(() => {
    if (loading.value) return ''
    if (!semesterId.value) {
      return 'Pilih tahun ajaran dan semester terlebih dahulu.'
    }
    if (assignments.value.length === 0) {
      return 'Belum ada jadwal mengajar di semester ini.'
    }
    return 'Pilih tingkat, kelas, dan mata pelajaran terlebih dahulu.'
  })

  watch(semesterId, () => {
    gradeId.value = ''
    classroomId.value = ''
    subjectId.value = ''
  })
  watch(gradeOptions, (options) => pickOption(gradeId, options), {
    immediate: true,
  })
  watch(classroomOptions, (options) => pickOption(classroomId, options), {
    immediate: true,
  })
  watch(subjectOptions, (options) => pickOption(subjectId, options), {
    immediate: true,
  })

  return {
    semesters,
    semesterId,
    gradeId,
    classroomId,
    subjectId,
    gradeOptions,
    classroomOptions,
    subjectOptions,
    selected,
    loading,
    hint,
  }
}
