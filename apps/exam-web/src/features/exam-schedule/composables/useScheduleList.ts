import { computed, type Ref } from 'vue'
import { usePagedList } from '@/features/exam-bank/composables/usePagedList'
import type { ExamCategory } from '@/features/exam-shared/examType'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
import { examScheduleApi } from '../api/examScheduleApi'
import type { ExamScheduleStatus } from '../types'

export interface ScheduleFilters {
  status: Ref<string>
  category?: Ref<ExamCategory | undefined>
}

const unless = (value: string) => (value === 'ALL' ? undefined : value)

export function useScheduleList(
  filters: ScheduleFilters,
  page: Ref<number>,
  pageSize: Ref<number>,
) {
  const list = usePagedList({
    page,
    pageSize,
    scope: ['exam-schedule', 'schedules'],
    filters: { status: filters.status, category: filters.category },
    fetchPage: async (current, limit) => {
      const status = unless(filters.status.value) as
        ExamScheduleStatus | undefined
      const category = filters.category?.value
      if (limit > 100) {
        const data = await fetchAllPages((nextPage, size) =>
          examScheduleApi.getSchedules({
            page: nextPage,
            limit: size,
            status,
            category,
          }),
        )
        return {
          data,
          meta: { total: data.length, page: 1, limit: data.length },
        }
      }
      return examScheduleApi.getSchedules({
        page: current,
        limit,
        status,
        category,
      })
    },
    errorMessage: 'Gagal memuat daftar jadwal.',
  })

  return {
    ...list,
    filtersPending: computed(() => list.isPlaceholderData.value),
    schedules: list.items,
  }
}
