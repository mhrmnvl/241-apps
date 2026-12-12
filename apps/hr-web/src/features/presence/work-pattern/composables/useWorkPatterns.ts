import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { workPatternApi } from '../api/workPatternApi'
import type {
  BulkNonWorkingDayItem,
  CreateWorkPatternAssignmentInput,
  WorkPatternDay,
} from '../types'

export const workPatternKeys = {
  all: ['presence', 'work-patterns'] as const,
  assignments: ['presence', 'work-pattern-assignments'] as const,
  nonWorkingDays: (year: number) =>
    ['presence', 'non-working-days', year] as const,
  periods: (year: number) => ['presence', 'periods', year] as const,
}

export function useWorkPatterns() {
  return useQuery({
    queryKey: workPatternKeys.all,
    queryFn: () => workPatternApi.listPatterns(),
  })
}

export function useWorkPatternAssignments() {
  return useQuery({
    queryKey: workPatternKeys.assignments,
    queryFn: () => workPatternApi.listAssignments(),
  })
}

export function useNonWorkingDays(year: Ref<number>) {
  return useQuery({
    queryKey: computed(() => workPatternKeys.nonWorkingDays(year.value)),
    queryFn: () => workPatternApi.listNonWorkingDays(year.value),
  })
}

export function useAttendancePeriods(year: Ref<number>) {
  return useQuery({
    queryKey: computed(() => workPatternKeys.periods(year.value)),
    queryFn: () => workPatternApi.listPeriods(year.value),
  })
}

export function useWorkPatternMutations() {
  const queryClient = useQueryClient()

  const savePatternMutation = useMutation({
    mutationFn: async (payload: {
      id?: string
      name: string
      graceMinutes: number
      isDefault: boolean
      days: WorkPatternDay[]
    }) => {
      const saved = payload.id
        ? await workPatternApi.updatePattern(payload.id, {
            name: payload.name,
            graceMinutes: payload.graceMinutes,
            isDefault: payload.isDefault,
          })
        : await workPatternApi.createPattern({
            name: payload.name,
            graceMinutes: payload.graceMinutes,
            isDefault: payload.isDefault,
          })
      await workPatternApi.replacePatternDays(saved.id, payload.days)
      return saved
    },
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: workPatternKeys.all }),
  })

  const deletePatternMutation = useMutation({
    mutationFn: (id: string) => workPatternApi.deletePattern(id),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: workPatternKeys.all }),
  })

  const createAssignmentMutation = useMutation({
    mutationFn: (body: CreateWorkPatternAssignmentInput) =>
      workPatternApi.createAssignment(body),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: workPatternKeys.assignments }),
  })

  const bulkImportHolidaysMutation = useMutation({
    mutationFn: (days: BulkNonWorkingDayItem[]) =>
      workPatternApi.bulkImportNonWorkingDays(days),
    onSuccess: () =>
      queryClient.invalidateQueries({
        queryKey: ['presence', 'non-working-days'],
      }),
  })

  const deleteHolidayMutation = useMutation({
    mutationFn: (id: string) => workPatternApi.deleteNonWorkingDay(id),
    onSuccess: () =>
      queryClient.invalidateQueries({
        queryKey: ['presence', 'non-working-days'],
      }),
  })

  const closePeriodMutation = useMutation({
    mutationFn: (payload: { year: number; month: number }) =>
      workPatternApi.closePeriod(payload.year, payload.month),
    onSuccess: (_data, payload) =>
      queryClient.invalidateQueries({
        queryKey: workPatternKeys.periods(payload.year),
      }),
  })

  return {
    savePatternMutation,
    deletePatternMutation,
    createAssignmentMutation,
    bulkImportHolidaysMutation,
    deleteHolidayMutation,
    closePeriodMutation,
  }
}
