import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import { PAYER_KINDS } from '../../shared/config'
import { referencesService } from '../../shared/services/referencesService'
import type { StudentBillItem } from '../../shared/types'
import { feeConfigsService } from '../services/feeConfigsService'
import { useFeeConfigMutations } from './useFeeConfigMutations'
import { queryKeys } from '@/shared/queryKeys'

export interface PayerLookupDisplay {
  userId: string
  name: string
  code: string
  kind: StudentBillItem['payerKind']
}

export function useFeeConfigs() {
  const { can } = useRoleGuard()

  const canRead = computed(
    () => can('finance-fee-configs.read') || can('finance-fee-configs.manage'),
  )
  const canManage = computed(() => can('finance-fee-configs.manage'))
  const canReadReferences = computed(() => can('finance-reports.read'))

  const feeTypesQuery = useQuery({
    queryKey: queryKeys.feeConfigsTypes,
    queryFn: () => feeConfigsService.listFeeTypes(),
    enabled: canRead,
  })

  const feePackagesQuery = useQuery({
    queryKey: queryKeys.feeConfigsPackages,
    queryFn: () => feeConfigsService.listFeePackages(),
    enabled: canRead,
  })

  const concessionsQuery = useQuery({
    queryKey: queryKeys.feeConfigsConcessions,
    queryFn: () => feeConfigsService.listConcessions(),
    enabled: canRead,
  })

  const fundsQuery = useQuery({
    queryKey: queryKeys.funds,
    queryFn: () => fundsService.listFunds(),
  })

  const accountsQuery = useQuery({
    queryKey: queryKeys.accounts,
    queryFn: () => accountsService.listAccounts(),
  })

  const studentsQuery = useQuery({
    queryKey: queryKeys.referencesStudentsAll,
    queryFn: () => referencesService.searchStudents(),
    enabled: canReadReferences,
  })

  const applicantsQuery = useQuery({
    queryKey: queryKeys.referencesApplicantsAll,
    queryFn: () => referencesService.searchApplicants(),
    enabled: canReadReferences,
  })

  const payersByUserId = computed(() => {
    const map = new Map<string, PayerLookupDisplay>()
    for (const applicant of applicantsQuery.data.value ?? []) {
      map.set(applicant.userId, {
        userId: applicant.userId,
        name: applicant.fullName,
        code: applicant.registrationNumber,
        kind: PAYER_KINDS.APPLICANT,
      })
    }
    for (const student of studentsQuery.data.value ?? []) {
      map.set(student.userId, {
        userId: student.userId,
        name: student.fullName?.trim() || student.nis,
        code: student.nis,
        kind: PAYER_KINDS.STUDENT,
      })
    }
    return map
  })

  const mutations = useFeeConfigMutations()

  return {
    canManage,
    feeTypes: computed(() => feeTypesQuery.data.value ?? []),
    feeTypesPending: feeTypesQuery.isPending,
    feeTypesError: feeTypesQuery.isError,
    refetchFeeTypes: feeTypesQuery.refetch,
    feePackages: computed(() => feePackagesQuery.data.value ?? []),
    feePackagesPending: feePackagesQuery.isPending,
    feePackagesError: feePackagesQuery.isError,
    refetchFeePackages: feePackagesQuery.refetch,
    concessions: computed(() => concessionsQuery.data.value ?? []),
    concessionsPending: concessionsQuery.isPending,
    concessionsError: concessionsQuery.isError,
    refetchConcessions: concessionsQuery.refetch,
    funds: computed(() => fundsQuery.data.value ?? []),
    accounts: computed(() => accountsQuery.data.value ?? []),
    students: computed(() => studentsQuery.data.value ?? []),
    applicants: computed(() => applicantsQuery.data.value ?? []),
    payersByUserId,
    ...mutations,
  }
}
