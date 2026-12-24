import { computed } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { Trophy } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type { MenuItem } from '@mts241alikhlash/web-shared/types/menu.types'
import { useSemestersQuery } from '@/features/lookup/semester'
import { extracurricularApi } from '../api/extracurricularApi'

export function useExtracurricularSidebarMenu() {
  const { hasPermission } = useAuthSession()
  const canManageAll = computed(() =>
    hasPermission('extracurricular-scores.manage-all'),
  )
  const canReadScores = computed(() =>
    hasPermission('extracurricular-scores.read'),
  )
  const canReadSemesters = computed(() => hasPermission('semesters.read'))

  const semestersQuery = useSemestersQuery({
    enabled: computed(() => canReadScores.value && !canManageAll.value),
  })

  const activeSemesterId = computed<string>(() => {
    const list = semestersQuery.data.value ?? []
    const active = findActive(list)
    return active?.id ?? ''
  })

  const readyToLoad = computed(
    () =>
      canReadScores.value &&
      !canManageAll.value &&
      (!canReadSemesters.value || !semestersQuery.isPending.value),
  )

  const listQuery = useQuery({
    queryKey: computed(() => [
      'extracurricular',
      'sidebar-list',
      activeSemesterId.value,
    ]),
    queryFn: () =>
      extracurricularApi.list(activeSemesterId.value || undefined, {
        mineOnly: true,
      }),
    enabled: readyToLoad,
    staleTime: 2 * 60_000,
  })

  const extracurricularMenuItem = computed<MenuItem | null>(() => {
    if (canManageAll.value) {
      return {
        key: 'additional-extracurricular',
        title: 'Ekstrakurikuler',
        url: '/extracurricular',
        icon: Trophy,
        requiredPermission: 'extracurricular-scores.manage-all',
      }
    }

    const items = [...(listQuery.data.value ?? [])].sort((a, b) =>
      a.name.localeCompare(b.name, 'id', { numeric: true }),
    )
    if (items.length === 0) return null

    return {
      key: 'additional-extracurricular',
      title: 'Ekstrakurikuler',
      url: '#',
      icon: Trophy,
      items: items.map((item) => ({
        key: `extracurricular-${item.id}`,
        title: item.name,
        url: `/extracurricular/${item.id}`,
        requiredPermission: 'extracurricular-scores.read',
      })),
    }
  })

  return {
    extracurricularMenuItem,
    isLoading: listQuery.isPending,
  }
}
