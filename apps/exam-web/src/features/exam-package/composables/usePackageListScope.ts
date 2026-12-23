import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { examBankService } from '@/features/exam-bank/services/examBankService'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'

export function usePackageListScope() {
  const route = useRoute()
  const { hasPermission } = useAuthSession()
  const store = useExamPackageStore()
  const bankStore = useExamBankStore()

  const routeSubjectId = computed(() =>
    typeof route?.params?.subjectId === 'string' && route.params.subjectId
      ? route.params.subjectId
      : '',
  )
  const scopedBySubject = computed(() => Boolean(routeSubjectId.value))

  const search = ref('')
  const subjectId = ref(routeSubjectId.value || 'ALL')
  const gradeId = ref('ALL')
  const status = ref('ALL')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  watch(routeSubjectId, (next) => {
    subjectId.value = next || 'ALL'
    gradeId.value = 'ALL'
    status.value = 'ALL'
    page.value = 1
  })

  watch(
    [search, subjectId, gradeId, status],
    () => {
      page.value = 1
    },
    { flush: 'sync' },
  )

  const subjectTitle = computed(() => {
    if (!routeSubjectId.value) return 'Paket Soal'
    const fromStore = store.subjectName(routeSubjectId.value)
    if (fromStore !== '-') return fromStore
    const fromBank = bankStore.subjectName(routeSubjectId.value)
    return fromBank !== '-' ? fromBank : 'Paket Soal'
  })

  const isManager = computed(
    () => bankStore.manageAll || hasPermission('exam-questions.manage-all'),
  )

  const showBack = computed(() => scopedBySubject.value && isManager.value)

  useBreadcrumbs(() =>
    scopedBySubject.value
      ? [
          { title: 'Bank Soal', href: '#' },
          {
            title: 'Paket Soal',
            href: isManager.value ? '/exam/packages' : '#',
          },
          { title: subjectTitle.value },
        ]
      : [
          { title: 'Bank Soal', href: '#' },
          { title: 'Paket Soal', href: '/exam/packages' },
        ],
  )

  const activeFiltersCount = computed(() => {
    const active = scopedBySubject.value
      ? [gradeId, status]
      : [subjectId, gradeId, status]
    return active.filter((filter) => filter.value !== 'ALL').length
  })

  function resetFilters() {
    if (!scopedBySubject.value) subjectId.value = 'ALL'
    gradeId.value = 'ALL'
    status.value = 'ALL'
  }

  function changePageSize(size: number) {
    pageSize.value = size
    page.value = 1
  }

  onMounted(() => {
    void examPackageService.loadReferences()
    if (scopedBySubject.value && !bankStore.scope) {
      void examBankService.loadReferences()
    }
  })

  return {
    routeSubjectId,
    scopedBySubject,
    search,
    subjectId,
    gradeId,
    status,
    page,
    pageSize,
    subjectTitle,
    showBack,
    activeFiltersCount,
    resetFilters,
    changePageSize,
  }
}
