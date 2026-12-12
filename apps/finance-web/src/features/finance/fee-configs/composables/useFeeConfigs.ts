import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import { PAYER_KINDS } from '../../shared/config'
import { referencesService } from '../../shared/services/referencesService'
import type { StudentBillItem } from '../../shared/types'
import { feeConfigsService } from '../services/feeConfigsService'
import { useFeeConfigMutations } from './useFeeConfigMutations'

export interface PayerLookupDisplay {
  userId: string
  name: string
  code: string
  kind: StudentBillItem['payerKind']
}

export function useFeeConfigs() {
  const { hasPermission } = useAuthSession()

  const canRead = computed(
    () =>
      hasPermission('finance-fee-configs.read') ||
      hasPermission('finance-fee-configs.manage'),
  )
  const canManage = computed(() => hasPermission('finance-fee-configs.manage'))
  const canReadReferences = computed(() =>
    hasPermission('finance-reports.read'),
  )

  const feeTypesQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'types'],
    queryFn: () => feeConfigsService.listFeeTypes(),
    enabled: canRead,
  })

  const feePackagesQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'packages'],
    queryFn: () => feeConfigsService.listFeePackages(),
    enabled: canRead,
  })

  const concessionsQuery = useQuery({
    queryKey: ['finance', 'fee-configs', 'concessions'],
    queryFn: () => feeConfigsService.listConcessions(),
    enabled: canRead,
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  const accountsQuery = useQuery({
    queryKey: ['finance', 'accounts'],
    queryFn: () => accountsService.listAccounts(),
  })

  const studentsQuery = useQuery({
    queryKey: ['finance', 'references', 'students', 'all'],
    queryFn: () => referencesService.searchStudents({ limit: 1000 }),
    enabled: canReadReferences,
  })

  const applicantsQuery = useQuery({
    queryKey: ['finance', 'references', 'applicants', 'all'],
    queryFn: () => referencesService.searchApplicants({ limit: 1000 }),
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
