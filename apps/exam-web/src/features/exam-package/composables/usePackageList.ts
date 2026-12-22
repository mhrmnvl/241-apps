import { gradeLevel } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, type Ref } from 'vue'
import { refDebounced } from '@vueuse/core'
import { usePagedList } from '@/features/exam-bank/composables/usePagedList'
import { examPackageApi } from '../api/examPackageApi'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageStatus, ExamPackageSummary } from '../types'

export interface PackageFilters {
  search: Ref<string>
  subjectId: Ref<string>
  gradeId: Ref<string>
  status: Ref<string>
}

const unless = (value: string) => (value === 'ALL' ? undefined : value)

function gradeRank(
  gradeId: string,
  levels: Map<string, number | null | undefined>,
  gradeName: (id: string) => string,
): number {
  const level = levels.get(gradeId)
  if (typeof level === 'number' && Number.isFinite(level)) return level
  return gradeLevel(gradeName(gradeId)) ?? Number.MAX_SAFE_INTEGER
}

function sortByGrade(
  items: ExamPackageSummary[],
  levels: Map<string, number | null | undefined>,
  gradeName: (id: string) => string,
): ExamPackageSummary[] {
  return [...items].sort((a, b) => {
    const diff =
      gradeRank(a.gradeId, levels, gradeName) -
      gradeRank(b.gradeId, levels, gradeName)
    if (diff !== 0) return diff
    return a.title.localeCompare(b.title, 'id', { numeric: true })
  })
}

export function usePackageList(
  filters: PackageFilters,
  page: Ref<number>,
  pageSize: Ref<number>,
) {
  const store = useExamPackageStore()
  const debouncedSearch = refDebounced(filters.search, 300)

  const list = usePagedList({
    page,
    pageSize,
    scope: ['exam-package', 'packages'],
    filters: {
      search: debouncedSearch,
      subjectId: filters.subjectId,
      gradeId: filters.gradeId,
      status: filters.status,
    },
    fetchPage: (current, limit) =>
      examPackageApi.getPackages({
        page: current,
        limit,
        search: debouncedSearch.value.trim() || undefined,
        subjectId: unless(filters.subjectId.value),
        gradeId: unless(filters.gradeId.value),
        status: unless(filters.status.value) as ExamPackageStatus | undefined,
      }),
    errorMessage: 'Gagal memuat daftar paket.',
  })

  const gradeLevels = computed(
    () => new Map(store.grades.map((grade) => [grade.id, grade.level])),
  )

  return {
    ...list,
    filtersPending: computed(
      () =>
        filters.search.value !== debouncedSearch.value ||
        list.isPlaceholderData.value,
    ),
    packages: computed(() =>
      sortByGrade(list.items.value, gradeLevels.value, store.gradeName),
    ),
  }
}
