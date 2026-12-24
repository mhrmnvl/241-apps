import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { meLibraryService } from '../services/meLibraryService'
import type {
  MyFineStatus,
  MyFinesQuery,
  MyLoanStatus,
  MyLoansQuery,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useMyLibrary() {
  const { can } = useRoleGuard()
  const canReadOwn = computed(() => can('library-loans.read-own'))

  const loanPage = ref(1)
  const loanPageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const loanStatus = ref<MyLoanStatus | 'ALL'>('ALL')

  const finePage = ref(1)
  const finePageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const fineStatus = ref<MyFineStatus | 'ALL'>('ALL')

  watch([loanStatus, loanPageSize], () => {
    loanPage.value = 1
  })
  watch([fineStatus, finePageSize], () => {
    finePage.value = 1
  })

  const loanParams = computed<MyLoansQuery>(() => ({
    page: loanPage.value,
    limit: loanPageSize.value,
    status: loanStatus.value === 'ALL' ? undefined : loanStatus.value,
  }))

  const fineParams = computed<MyFinesQuery>(() => ({
    page: finePage.value,
    limit: finePageSize.value,
    status: fineStatus.value === 'ALL' ? undefined : fineStatus.value,
  }))

  const loansQuery = useQuery({
    queryKey: queryKeys.myLoansList(loanParams),
    queryFn: () => meLibraryService.listMyLoans(loanParams.value),
    enabled: canReadOwn,
  })

  const finesQuery = useQuery({
    queryKey: queryKeys.myFinesList(fineParams),
    queryFn: () => meLibraryService.listMyFines(fineParams.value),
    enabled: canReadOwn,
  })

  return {
    canReadOwn,
    loanPage,
    loanPageSize,
    loanStatus,
    loans: computed(() => loansQuery.data.value?.data ?? []),
    totalLoans: computed(() => loansQuery.data.value?.meta.total ?? 0),
    loansPending: loansQuery.isPending,
    loansError: loansQuery.isError,
    refetchLoans: loansQuery.refetch,
    finePage,
    finePageSize,
    fineStatus,
    fines: computed(() => finesQuery.data.value?.data ?? []),
    totalFines: computed(() => finesQuery.data.value?.meta.total ?? 0),
    finesPending: finesQuery.isPending,
    finesError: finesQuery.isError,
    refetchFines: finesQuery.refetch,
  }
}
