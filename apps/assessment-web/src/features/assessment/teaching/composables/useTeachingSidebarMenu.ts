import { computed } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { BookOpen } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { useSemestersQuery } from '@/features/lookup/semester'
import { teachingAssignmentApi } from '@/features/lookup/teaching-assignment'
import {
  classroomLabel,
  gradeLevelOf,
  gradeNameOf,
  groupTeachingAssignmentsBySubject,
} from '../logic/groupTeachingAssignments'
import { teachingQueryKeys } from '../queryKeys'

export function useTeachingSidebarMenu() {
  const { hasPermission } = useAuthSession()
  const canReadOwn = computed(() =>
    hasPermission('teaching-assignments.read-own'),
  )
  const canReadSemesters = computed(() => hasPermission('semesters.read'))

  const semestersQuery = useSemestersQuery({
    enabled: canReadOwn,
  })

  const activeSemesterId = computed<string | null>(() => {
    const list = semestersQuery.data.value ?? []
    const active = findActive(list)
    return active?.id ?? null
  })

  const readyToLoad = computed(
    () =>
      canReadOwn.value &&
      (!canReadSemesters.value || !semestersQuery.isPending.value),
  )

  const mineQuery = useQuery({
    queryKey: computed(() => teachingQueryKeys.mine(activeSemesterId.value)),
    queryFn: () =>
      teachingAssignmentApi.listMine(
        activeSemesterId.value
          ? { semesterId: activeSemesterId.value }
          : undefined,
      ),
    enabled: readyToLoad,
    staleTime: 2 * 60_000,
  })

  const teachingSection = computed<MenuSection | null>(() => {
    const assignments = mineQuery.data.value ?? []
    if (assignments.length === 0) return null

    const groups = groupTeachingAssignmentsBySubject(assignments)
    return {
      key: 'teaching-subjects',
      label: 'Tugas Utama',
      items: groups.map((group) => {
        const byGrade = new Map<
          string,
          { label: string; items: typeof group.assignments }
        >()
        for (const assignment of group.assignments) {
          const level = gradeLevelOf(assignment)
          const gradeKey =
            level < Number.MAX_SAFE_INTEGER
              ? String(level)
              : gradeNameOf(assignment)
          const gradeLabel =
            level < Number.MAX_SAFE_INTEGER
              ? `Tingkat ${level}`
              : gradeNameOf(assignment)
          const existing = byGrade.get(gradeKey)
          if (existing) {
            existing.items.push(assignment)
          } else {
            byGrade.set(gradeKey, { label: gradeLabel, items: [assignment] })
          }
        }
        return {
          key: `teaching-subject-${group.subjectId}`,
          title: group.subjectName,
          url: '#',
          icon: BookOpen,
          items: Array.from(byGrade.entries()).map(
            ([gradeKey, gradeGroup]) => ({
              key: `teaching-subject-${group.subjectId}-grade-${gradeKey}`,
              title: gradeGroup.label,
              url: '#',
              items: gradeGroup.items.map((assignment) => ({
                key: `teaching-class-${assignment.id}`,
                title: `Kelas ${classroomLabel(assignment)}`,
                url: `/teaching/${assignment.id}`,
                requiredPermission: 'assessment-items.read',
              })),
            }),
          ),
        }
      }),
    }
  })

  return {
    teachingSection,
    activeSemesterId,
    isLoading: mineQuery.isPending,
  }
}
