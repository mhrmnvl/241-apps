import { computed, type Ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  filterClassroomsByGrade,
  gradeIdOf,
  gradeLabelOf,
  gradeLevelOf,
  type Classroom,
} from '@/features/lookup/classroom'
import type { Semester } from '@/features/lookup/semester'
import { studentApi } from '@/features/lookup/student'
import { attendanceQueryKeys } from '../queryKeys'
import type { ClassroomDrillRow, GradeDrillRow } from '../types'

export function useAttendanceDrill(options: {
  semesters: Ref<Semester[]>
  classrooms: Ref<Classroom[]>
  selectedSemesterId: Ref<string>
  canStudents: Ref<boolean>
}) {
  const route = useRoute()
  const router = useRouter()

  function queryValue(name: string): string | null {
    const raw = route.query[name]
    const value = Array.isArray(raw) ? raw[0] : raw
    return typeof value === 'string' && value !== '' ? value : null
  }

  const activeGradeId = computed(() => queryValue('grade'))
  const activeClassroomId = computed(() =>
    activeGradeId.value ? queryValue('classroom') : null,
  )
  const level = computed<'grade' | 'classroom' | 'student'>(() => {
    if (activeClassroomId.value) return 'student'
    if (activeGradeId.value) return 'classroom'
    return 'grade'
  })

  const activeSemester = computed(
    () =>
      options.semesters.value.find(
        (s) => s.id === options.selectedSemesterId.value,
      ) ?? null,
  )
  const semesterClassrooms = computed(() =>
    options.classrooms.value.filter(
      (c) =>
        !activeSemester.value ||
        c.academicYearId === activeSemester.value.academicYearId,
    ),
  )

  const gradeRows = computed<GradeDrillRow[]>(() => {
    const grouped = new Map<string, Set<string>>()
    for (const c of semesterClassrooms.value) {
      const id = gradeIdOf(c)
      const set = grouped.get(id) ?? new Set<string>()
      set.add(c.id)
      grouped.set(id, set)
    }
    return [...grouped.entries()]
      .map(([id, ids]) => {
        const first = options.classrooms.value.find(
          (c) => c.id === ids.values().next().value,
        )
        return {
          id,
          name: first ? gradeLabelOf(first) : '-',
          level: gradeLevelOf(first),
          classroomCount: ids.size,
        }
      })
      .sort((a, b) => a.level - b.level)
  })

  const classroomRows = computed<ClassroomDrillRow[]>(() =>
    filterClassroomsByGrade(
      semesterClassrooms.value,
      activeGradeId.value ?? '',
      '',
    )
      .map((c) => ({ id: c.id, name: c.code ?? c.name ?? '-' }))
      .sort((a, b) => a.name.localeCompare(b.name, 'id', { numeric: true })),
  )

  const countsQuery = useQuery({
    queryKey: computed(() =>
      attendanceQueryKeys.studentCounts(
        options.selectedSemesterId.value,
        classroomRows.value.map((r) => r.id),
      ),
    ),
    queryFn: async () => {
      const totals = await Promise.all(
        classroomRows.value.map((row) =>
          studentApi
            .count({
              classroomId: row.id,
              semesterId: options.selectedSemesterId.value,
            })
            .catch(() => null),
        ),
      )
      const counts = new Map<string, number>()
      totals.forEach((total, idx) => {
        const row = classroomRows.value[idx]
        if (row && total !== null) counts.set(row.id, total)
      })
      return counts
    },
    enabled: computed(
      () =>
        level.value === 'classroom' &&
        options.canStudents.value &&
        Boolean(options.selectedSemesterId.value) &&
        classroomRows.value.length > 0,
    ),
  })
  const studentCounts = computed(
    () => countsQuery.data.value ?? new Map<string, number>(),
  )

  const gradeName = computed(
    () =>
      gradeRows.value.find((item) => item.id === activeGradeId.value)?.name ??
      '-',
  )
  const classroomName = computed(
    () =>
      classroomRows.value.find((item) => item.id === activeClassroomId.value)
        ?.name ?? '-',
  )
  const pageTitle = computed(() => {
    if (level.value === 'student') return `Kelas ${classroomName.value}`
    if (level.value === 'classroom') return `Tingkat ${gradeName.value}`
    return 'Input Presensi'
  })
  const backLabel = computed(() =>
    level.value === 'student'
      ? 'Kembali ke daftar kelas'
      : 'Kembali ke daftar tingkat',
  )

  function pushDrill(query: Record<string, string>) {
    void router.push({ path: '/attendance/input', query })
  }

  function goBack() {
    if (level.value === 'student') {
      pushDrill({ grade: activeGradeId.value ?? '' })
    } else {
      pushDrill({})
    }
  }

  useBreadcrumbs(() => [
    { title: 'Presensi', href: '#' },
    { title: 'Input Presensi', href: '/attendance/input' },
    ...(activeGradeId.value
      ? [{ title: `Tingkat ${gradeName.value}`, href: '#' }]
      : []),
    ...(activeClassroomId.value
      ? [{ title: `Kelas ${classroomName.value}`, href: '#' }]
      : []),
  ])

  return {
    activeGradeId,
    activeClassroomId,
    level,
    gradeRows,
    classroomRows,
    studentCounts,
    pageTitle,
    backLabel,
    pushDrill,
    goBack,
  }
}
