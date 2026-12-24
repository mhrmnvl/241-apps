import { computed } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { UserRound } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type { MenuItem } from '@mts241alikhlash/web-shared/types/menu.types'
import { useSemestersQuery } from '@/features/lookup/semester'
import { homeroomApi } from '../api/homeroomApi'

export function useHomeroomSidebarMenu() {
  const { hasPermission } = useAuthSession()
  const canReadAll = computed(() => hasPermission('homeroom-records.read-all'))
  const canReadHomeroom = computed(
    () => hasPermission('homeroom-records.read') || canReadAll.value,
  )
  const canReadSemesters = computed(() => hasPermission('semesters.read'))

  const semestersQuery = useSemestersQuery({
    enabled: computed(() => canReadHomeroom.value && !canReadAll.value),
  })

  const activeSemesterId = computed<string>(() => {
    const list = semestersQuery.data.value ?? []
    const active = findActive(list)
    return active?.id ?? ''
  })

  const readyToLoad = computed(
    () =>
      canReadHomeroom.value &&
      !canReadAll.value &&
      (!canReadSemesters.value || !semestersQuery.isPending.value),
  )

  const classroomsQuery = useQuery({
    queryKey: computed(() => [
      'homeroom',
      'sidebar-classrooms',
      activeSemesterId.value,
    ]),
    queryFn: () =>
      homeroomApi.getClassrooms(activeSemesterId.value || undefined, {
        mineOnly: true,
      }),
    enabled: readyToLoad,
    staleTime: 2 * 60_000,
  })

  const homeroomMenuItem = computed<MenuItem | null>(() => {
    if (!canReadHomeroom.value) return null
    if (!canReadAll.value) {
      const classrooms = classroomsQuery.data.value ?? []
      if (classrooms.length === 0) return null
    }

    return {
      key: 'additional-homeroom',
      title: 'Wali Kelas',
      url: '#',
      icon: UserRound,
      items: [
        {
          key: 'homeroom-students',
          title: 'Data Siswa',
          url: '/class-teacher/students',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-attendance',
          title: 'Absen Siswa',
          url: '/class-teacher/attendance',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-conduct',
          title: 'Sikap Siswa',
          url: '/class-teacher/conduct',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-notes',
          title: 'Catatan Wali Kelas',
          url: '/class-teacher/notes',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-achievements',
          title: 'Prestasi',
          url: '/class-teacher/achievements',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-status',
          title: 'Status Nilai',
          url: '/class-teacher/score-status',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-my-ledger',
          title: 'Legger',
          url: '/class-teacher/my-ledger',
          requiredPermission: 'homeroom-records.read',
        },
        {
          key: 'homeroom-report-card',
          title: 'Rapor Siswa',
          url: '/class-teacher/report-card',
          requiredPermission: 'homeroom-records.read',
        },
      ],
    }
  })

  return {
    homeroomMenuItem,
    isLoading: classroomsQuery.isPending,
  }
}
