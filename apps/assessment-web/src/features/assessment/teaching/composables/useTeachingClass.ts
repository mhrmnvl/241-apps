import { computed, type Ref } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { fetchItemsForAssignments } from '@/features/assessment/assessment-item'
import { useSemestersQuery } from '@/features/lookup/semester'
import {
  teachingAssignmentApi,
  type TeachingAssignment,
} from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { teachingQueryKeys } from '../queryKeys'

export function useTeachingClass(teachingAssignmentId: Ref<string>) {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const canReadOwn = computed(() => can('teaching-assignments.read-own'))
  const canReadAll = computed(() => can('teaching-assignments.read'))
  const canReadSemesters = computed(() => can('semesters.read'))

  const semestersQuery = useSemestersQuery()
  const activeSemesterId = computed<string | null>(() => {
    const list = semestersQuery.data.value ?? []
    const active = findActive(list)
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
    queryFn: () => fetchItemsForAssignments([teachingAssignmentId.value]),
    enabled: computed(() => teachingAssignmentId.value.length > 0),
  })

  const allItems = computed(() => itemsQuery.data.value ?? [])
  const summativeItems = computed(() =>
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
    summativeItems,
    sasItems,
    loadingAssignment,
    loadingItems: itemsQuery.isPending,
    failure: loadFailure(mineQuery, allQuery),
    itemsFailure: loadFailure(itemsQuery),
    refreshItems,
  }
}
