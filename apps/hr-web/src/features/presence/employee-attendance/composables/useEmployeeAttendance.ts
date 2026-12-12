import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { employeeAttendanceApi } from '../api/employeeAttendanceApi'
import type {
  CreateDailyPresenceInput,
  PresenceDayStatus,
  UpdateDailyPresenceInput,
} from '../types'

export const attendanceKeys = {
  all: ['presence', 'daily-records'] as const,
  day: (date: string, status?: PresenceDayStatus) =>
    [...attendanceKeys.all, 'day', date, status ?? 'ALL'] as const,
  detail: (id: string) => [...attendanceKeys.all, 'detail', id] as const,
  recap: (year: number, month: number) =>
    [...attendanceKeys.all, 'recap', year, month] as const,
  mine: () => [...attendanceKeys.all, 'me'] as const,
}

export function useDailyAttendance(
  date: Ref<string>,
  status?: Ref<PresenceDayStatus | undefined>,
) {
  return useQuery({
    queryKey: computed(() => attendanceKeys.day(date.value, status?.value)),
    queryFn: () => employeeAttendanceApi.listByDate(date.value, status?.value),
    enabled: computed(() => date.value.length > 0),
  })
}

export function useDailyAttendanceDetail(
  id: Ref<string>,
  enabled: Ref<boolean>,
) {
  return useQuery({
    queryKey: computed(() => attendanceKeys.detail(id.value)),
    queryFn: () => employeeAttendanceApi.getDetail(id.value),
    enabled: computed(() => enabled.value && id.value.length > 0),
  })
}

export function useMonthlyRecap(year: Ref<number>, month: Ref<number>) {
  return useQuery({
    queryKey: computed(() => attendanceKeys.recap(year.value, month.value)),
    queryFn: () => employeeAttendanceApi.getRecap(year.value, month.value),
  })
}

export function useMyAttendance() {
  return useQuery({
    queryKey: attendanceKeys.mine(),
    queryFn: () => employeeAttendanceApi.getMine(),
  })
}

export function useAttendanceMutations() {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: attendanceKeys.all })

  const createManualMutation = useMutation({
    mutationFn: (body: CreateDailyPresenceInput) =>
      employeeAttendanceApi.createManual(body),
    onSuccess: invalidate,
  })

  const correctMutation = useMutation({
    mutationFn: (payload: { id: string; body: UpdateDailyPresenceInput }) =>
      employeeAttendanceApi.correct(payload.id, payload.body),
    onSuccess: invalidate,
  })

  return { createManualMutation, correctMutation }
}
