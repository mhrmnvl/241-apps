import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, type Ref } from 'vue'
import { usePagedList } from '@/features/exam-bank/composables/usePagedList'
import type { ExamCategory } from '@/features/exam-shared/examType'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examScheduleApi } from '../api/examScheduleApi'
import type { ExamScheduleStatus } from '../types'

export interface ScheduleFilters {
  status: Ref<string>
  category?: Ref<ExamCategory | undefined>
}

const unless = (value: string) => (value === 'ALL' ? undefined : value)

export function useScheduleList(filters: ScheduleFilters) {
  const list = usePagedList({
    page: ref(1),
    pageSize: ref(PAGINATION.FETCH_PAGE_SIZE),
    scope: ['exam-schedule', 'schedules'],
    filters: { status: filters.status, category: filters.category },
    fetchPage: async () => {
      const status = unless(filters.status.value) as
        ExamScheduleStatus | undefined
      const category = filters.category?.value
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
    },
    errorMessage: 'Gagal memuat daftar jadwal.',
  })

  return {
    ...list,
    filtersPending: computed(() => list.isPlaceholderData.value),
    schedules: list.items,
  }
}
