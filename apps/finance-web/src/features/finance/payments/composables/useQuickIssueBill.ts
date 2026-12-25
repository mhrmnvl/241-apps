import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { billsService } from '../../bills/services/billsService'
import type {
  AcademicYearRefItem,
  FeePackageItem,
  FeeTypeItem,
  IssueBillPayload,
  SemesterRefItem,
  StudentBillItem,
} from '../../shared/types'
import { queryKeys } from '@/shared/queryKeys'

interface QuickIssueBillProps {
  open: boolean
  payerKind: StudentBillItem['payerKind']
  payerUserId: string
  feeTypes: FeeTypeItem[]
  feePackages: FeePackageItem[]
  academicYears: AcademicYearRefItem[]
  semesters: SemesterRefItem[]
}

export function useQuickIssueBill(
  props: QuickIssueBillProps,
  callbacks: { onIssued: (bill: StudentBillItem) => void; onClose: () => void },
) {
  const queryClient = useQueryClient()

  const mode = ref<'FEE_TYPE' | 'FEE_PACKAGE'>('FEE_TYPE')
  const feeTypeId = ref('')
  const feePackageId = ref('')
  const academicYearId = ref('')
  const semesterId = ref('NONE')
  const periodMonth = ref(String(Number(todayWib().slice(5, 7))))
  const periodYear = ref(Number(todayWib().slice(0, 4)))
  const issueDate = ref(todayWib())
  const amount = ref(0)
  const note = ref('')
  const submitError = ref<string | null>(null)

  const activeFeeTypes = computed(() =>
    props.feeTypes.filter((item) => item.isActive),
  )
  const activeFeePackages = computed(() =>
    props.feePackages.filter((item) => item.isActive),
  )
  const selectedFeeType = computed(
    () =>
      activeFeeTypes.value.find((item) => item.id === feeTypeId.value) ?? null,
  )
  const selectedFeePackage = computed(
    () =>
      activeFeePackages.value.find((item) => item.id === feePackageId.value) ??
      null,
  )
  const filteredSemesters = computed(() => {
    if (!academicYearId.value) return props.semesters
    return props.semesters.filter(
      (sem) => sem.academicYearId === academicYearId.value,
    )
  })

  function defaultAcademicYearId(): string {
    return findActive(props.academicYears)?.id ?? ''
  }

  watch(
    () => props.open,
    (isOpen) => {
      if (!isOpen) return
      const today = todayWib()
      mode.value = 'FEE_TYPE'
      feeTypeId.value = ''
      feePackageId.value = ''
      academicYearId.value = defaultAcademicYearId()
      semesterId.value = 'NONE'
      periodMonth.value = String(Number(today.slice(5, 7)))
      periodYear.value = Number(today.slice(0, 4))
      issueDate.value = today
      amount.value = 0
      note.value = ''
      submitError.value = null
    },
  )

  watch(
    () => props.academicYears,
    () => {
      if (props.open && !academicYearId.value) {
        academicYearId.value = defaultAcademicYearId()
      }
    },
  )

  watch(feeTypeId, (nextId) => {
    const ft = activeFeeTypes.value.find((item) => item.id === nextId)
    if (!ft) return
    amount.value = ft.defaultAmount
    if (ft.billingCycle === 'SEMESTER') {
      const activeSem = findActive(filteredSemesters.value)
      semesterId.value = activeSem?.id ?? 'NONE'
    } else {
      semesterId.value = 'NONE'
    }
  })

  watch(academicYearId, (nextYearId) => {
    if (
      semesterId.value !== 'NONE' &&
      !props.semesters.some(
        (sem) =>
          sem.id === semesterId.value && sem.academicYearId === nextYearId,
      )
    ) {
      semesterId.value = 'NONE'
    }
  })

  const issueMutation = useMutation({
    mutationFn: (payload: IssueBillPayload) => billsService.issue(payload),
    onSuccess: async (bill) => {
      toast.success(`Tagihan ${bill.billNumber} berhasil diterbitkan.`)
      await queryClient.invalidateQueries({ queryKey: queryKeys.bills })
      callbacks.onIssued(bill)
      callbacks.onClose()
    },
    onError: (error: unknown) => {
      submitError.value = readServiceError(
        error,
        'Gagal menerbitkan tagihan cepat.',
      )
    },
  })

  async function handleSubmit() {
    submitError.value = null
    if (!academicYearId.value) {
      submitError.value = 'Tahun ajaran wajib dipilih.'
      return
    }

    if (mode.value === 'FEE_TYPE') {
      if (!selectedFeeType.value) {
        submitError.value = 'Jenis biaya wajib dipilih.'
        return
      }
      if (!Number.isInteger(amount.value) || amount.value <= 0) {
        submitError.value =
          'Nominal tagihan harus bilangan bulat lebih besar dari 0.'
        return
      }
      const isMonthly = selectedFeeType.value.billingCycle === 'MONTHLY'
      const isSemester = selectedFeeType.value.billingCycle === 'SEMESTER'
      const parsedYear = Number(periodYear.value)
      if (
        isMonthly &&
        (!Number.isInteger(parsedYear) ||
          parsedYear < 2000 ||
          parsedYear > 2100)
      ) {
        submitError.value =
          'Tahun periode tagihan bulanan harus antara 2000 dan 2100.'
        return
      }
      const includeAmountOverride =
        amount.value !== selectedFeeType.value.defaultAmount

      await issueMutation.mutateAsync({
        payerKind: props.payerKind,
        payerUserId: props.payerUserId,
        feeTypeId: selectedFeeType.value.id,
        ...(includeAmountOverride ? { amount: amount.value } : {}),
        academicYearId: academicYearId.value,
        semesterId:
          isSemester && semesterId.value !== 'NONE' ? semesterId.value : null,
        periodYear: isMonthly ? parsedYear : null,
        periodMonth: isMonthly ? Number(periodMonth.value) : null,
        issueDate: issueDate.value || todayWib(),
        dueDate: null,
        isOpeningBalance: false,
        note: note.value.trim() || null,
      })
      return
    }

    if (!selectedFeePackage.value) {
      submitError.value = 'Paket biaya wajib dipilih.'
      return
    }

    await issueMutation.mutateAsync({
      payerKind: props.payerKind,
      payerUserId: props.payerUserId,
      feePackageId: selectedFeePackage.value.id,
      academicYearId: academicYearId.value,
      semesterId: null,
      periodYear: null,
      periodMonth: null,
      issueDate: issueDate.value || todayWib(),
      dueDate: null,
      isOpeningBalance: false,
      note: note.value.trim() || null,
    })
  }

  return {
    mode,
    feeTypeId,
    feePackageId,
    academicYearId,
    semesterId,
    periodMonth,
    periodYear,
    issueDate,
    amount,
    note,
    submitError,
    activeFeeTypes,
    activeFeePackages,
    selectedFeeType,
    selectedFeePackage,
    filteredSemesters,
    issueMutation,
    handleSubmit,
  }
}
