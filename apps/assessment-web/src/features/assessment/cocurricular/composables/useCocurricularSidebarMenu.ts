import { computed } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { Sparkles } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type { MenuItem } from '@mts241alikhlash/web-shared/types/menu.types'
import { useSemestersQuery } from '@/features/lookup/semester'
import { cocurricularApi } from '../api/cocurricularApi'

export function useCocurricularSidebarMenu() {
  const { hasPermission } = useAuthSession()
  const canManageAll = computed(() =>
    hasPermission('cocurricular-scores.manage-all'),
  )
  const canRead = computed(() => hasPermission('cocurricular-scores.read'))
  const canReadSemesters = computed(() => hasPermission('semesters.read'))

  const semestersQuery = useSemestersQuery({
    enabled: computed(() => canRead.value && !canManageAll.value),
  })

  const activeSemesterId = computed<string>(() => {
    const list = semestersQuery.data.value ?? []
    const active = findActive(list)
    return active?.id ?? ''
  })

  const readyToLoad = computed(
    () =>
      canRead.value &&
      !canManageAll.value &&
      (!canReadSemesters.value || !semestersQuery.isPending.value),
  )

  const classroomsQuery = useQuery({
    queryKey: computed(() => [
      'cocurricular',
      'sidebar-classrooms',
      activeSemesterId.value,
    ]),
    queryFn: () =>
      cocurricularApi.classrooms(activeSemesterId.value || undefined, {
        mineOnly: true,
      }),
    enabled: readyToLoad,
    staleTime: 2 * 60_000,
  })

  const cocurricularMenuItem = computed<MenuItem | null>(() => {
    if (canManageAll.value) {
      return {
        key: 'additional-cocurricular',
        title: 'Kokurikuler',
        url: '/cocurricular',
        icon: Sparkles,
        requiredPermission: 'cocurricular-scores.manage-all',
      }
    }

    const list = (classroomsQuery.data.value ?? [])
      .filter((cls) => cls.canManage)
      .sort((left, right) => {
        const levelDiff =
          (left.gradeLevel ?? Number.MAX_SAFE_INTEGER) -
          (right.gradeLevel ?? Number.MAX_SAFE_INTEGER)
        if (levelDiff !== 0) return levelDiff
        return left.code.localeCompare(right.code, 'id', { numeric: true })
      })
    if (list.length === 0) return null

    const byGrade = new Map<string, { label: string; items: typeof list }>()
    for (const cls of list) {
      const hasLevel = cls.gradeLevel !== null && cls.gradeLevel !== undefined
      const gradeKey = hasLevel
        ? String(cls.gradeLevel)
        : (cls.gradeName?.trim() ?? 'lainnya')
      const gradeLabel = hasLevel
        ? `Tingkat ${cls.gradeLevel}`
        : cls.gradeName?.trim() || 'Lainnya'
      const existing = byGrade.get(gradeKey)
      if (existing) existing.items.push(cls)
      else byGrade.set(gradeKey, { label: gradeLabel, items: [cls] })
    }

    return {
      key: 'additional-cocurricular',
      title: 'Kokurikuler',
      url: '#',
      icon: Sparkles,
      items: Array.from(byGrade.entries()).map(([gradeKey, group]) => ({
        key: `cocurricular-grade-${gradeKey}`,
        title: group.label,
        url: '#',
        items: group.items.map((cls) => ({
          key: `cocurricular-class-${cls.id}`,
          title: `Kelas ${cls.code}`,
          url: `/cocurricular/${cls.id}`,
          requiredPermission: 'cocurricular-scores.read',
        })),
      })),
    }
  })

  return {
    cocurricularMenuItem,
    isLoading: classroomsQuery.isPending,
  }
}
