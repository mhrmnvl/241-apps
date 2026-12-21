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

const ROMAN_ORDER: Record<string, number> = {
  I: 1,
  II: 2,
  III: 3,
  IV: 4,
  V: 5,
  VI: 6,
  VII: 7,
  VIII: 8,
  IX: 9,
  X: 10,
  XI: 11,
  XII: 12,
}

function gradeRank(
  gradeId: string,
  levels: Map<string, number | null | undefined>,
  gradeName: (id: string) => string,
): number {
  const level = levels.get(gradeId)
  if (typeof level === 'number' && Number.isFinite(level)) return level
  const label = gradeName(gradeId).toUpperCase()
  if (label in ROMAN_ORDER) return ROMAN_ORDER[label]
  const parsed = Number(label)
  return Number.isFinite(parsed) && parsed > 0
    ? parsed
    : Number.MAX_SAFE_INTEGER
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
