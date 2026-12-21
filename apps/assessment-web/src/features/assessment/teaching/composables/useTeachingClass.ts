import { computed, type Ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { assessmentItemApi } from '@/features/assessment/assessment-item'
import { useSemestersQuery } from '@/features/lookup/semester'
import {
  teachingAssignmentApi,
  type TeachingAssignment,
} from '@/features/lookup/teaching-assignment'
import { teachingQueryKeys } from '../queryKeys'

export function useTeachingClass(teachingAssignmentId: Ref<string>) {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canReadOwn = computed(() =>
    hasPermission('teaching-assignments.read-own'),
  )
  const canReadAll = computed(() => hasPermission('teaching-assignments.read'))
  const canReadSemesters = computed(() => hasPermission('semesters.read'))

  const semestersQuery = useSemestersQuery()
  const activeSemesterId = computed<string | null>(() => {
    const list = semestersQuery.data.value ?? []
    const active = list.find((item) => item.isActive) ?? list[0]
    return active?.id ?? null
  })

  const semestersReady = computed(
    () => !canReadSemesters.value || !semestersQuery.isPending.value,
  )

  const mineQuery = useQuery({
    queryKey: computed(() => teachingQueryKeys.mine(activeSemesterId.value)),
    queryFn: () =>
      teachingAssignmentApi.listMine(
        activeSemesterId.value
          ? { semesterId: activeSemesterId.value }
          : undefined,
      ),
    enabled: computed(() => canReadOwn.value && semestersReady.value),
    staleTime: 2 * 60_000,
  })

  const foundInMine = computed<TeachingAssignment | null>(
    () =>
      (mineQuery.data.value ?? []).find(
        (item) => item.id === teachingAssignmentId.value,
      ) ?? null,
  )

  const allQuery = useQuery({
    queryKey: computed(() => teachingQueryKeys.directory(null)),
    queryFn: () => teachingAssignmentApi.listAll(),
    enabled: computed(
      () =>
        canReadAll.value &&
        !foundInMine.value &&
        (!canReadOwn.value || !mineQuery.isPending.value),
    ),
    staleTime: 2 * 60_000,
  })

  const assignment = computed<TeachingAssignment | null>(() => {
    if (foundInMine.value) return foundInMine.value
    return (
      (allQuery.data.value ?? []).find(
        (item) => item.id === teachingAssignmentId.value,
      ) ?? null
    )
  })

  const itemsQuery = useQuery({
    queryKey: computed(() =>
      teachingQueryKeys.items(teachingAssignmentId.value),
    ),
    queryFn: async () => {
      const page = await assessmentItemApi.list({
        teachingAssignmentId: teachingAssignmentId.value,
        limit: 1000,
      })
      return page.data
    },
    enabled: computed(() => teachingAssignmentId.value.length > 0),
  })

  const allItems = computed(() => itemsQuery.data.value ?? [])
  const sumatifItems = computed(() =>
    allItems.value.filter((item) => item.type !== 'FINAL'),
  )
  const sasItems = computed(() =>
    allItems.value.filter((item) => item.type === 'FINAL'),
  )

  const loadingAssignment = computed(
    () =>
      !assignment.value &&
      ((canReadOwn.value && mineQuery.isPending.value) ||
        (canReadAll.value && allQuery.isPending.value)),
  )

  async function refreshItems() {
    await queryClient.invalidateQueries({
      queryKey: teachingQueryKeys.items(teachingAssignmentId.value),
    })
  }

  return {
    assignment,
    allItems,
    sumatifItems,
    sasItems,
    loadingAssignment,
    loadingItems: itemsQuery.isPending,
    itemsError: itemsQuery.error,
    refreshItems,
  }
}
