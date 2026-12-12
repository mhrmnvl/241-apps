import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { PAYER_KINDS } from '../../shared/config'
import { formatRupiah, todayIsoDate } from '../../shared/format'
import type {
  AcademicYearRefItem,
  ApplicantRefItem,
  FeePackageItem,
  FeeTypeItem,
  IssueBillPayload,
  SemesterRefItem,
  StudentBillItem,
  StudentRefItem,
} from '../../shared/types'
import { issueBillFormSchema } from '../schemas/billSchemas'

interface IssueBillFormProps {
  open: boolean
  feeTypes: FeeTypeItem[]
  feePackages: FeePackageItem[]
  academicYears: AcademicYearRefItem[]
  semesters: SemesterRefItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
}

export function useIssueBillForm(
  props: IssueBillFormProps,
  onEmitSubmit: (payload: IssueBillPayload) => void,
) {
  const feeTypeById = computed(
    () => new Map(props.feeTypes.map((ft) => [ft.id, ft])),
  )
  const feePackageById = computed(
    () => new Map(props.feePackages.map((pkg) => [pkg.id, pkg])),
  )

  const activeFeeTypeOptions = computed(() =>
    props.feeTypes
      .filter((ft) => ft.isActive)
      .map((ft) => ({
        value: ft.id,
        label: `${ft.code} - ${ft.name} (${formatRupiah(ft.defaultAmount)})`,
      })),
  )

  const activeFeePackageOptions = computed(() =>
    props.feePackages
      .filter((pkg) => pkg.isActive)
      .map((pkg) => {
        const total = pkg.items.reduce((sum, item) => sum + item.amount, 0)
        return {
          value: pkg.id,
          label: `${pkg.code} - ${pkg.name} (${formatRupiah(total)})`,
        }
      }),
  )

  const { handleSubmit, resetForm, values, setFieldValue } = useForm({
    validationSchema: issueBillFormSchema,
    initialValues: {
      payerKind: PAYER_KINDS.STUDENT,
      payerUserId: '',
      mode: 'FEE_TYPE' as 'FEE_TYPE' | 'FEE_PACKAGE',
      feeTypeId: '',
      feePackageId: '',
      academicYearId: '',
      semesterId: '',
      periodMonth: 'NONE',
      periodYear: Number(todayIsoDate().slice(0, 4)),
      issueDate: todayIsoDate(),
      dueDate: '',
      isOpeningBalance: false,
      amount: 0,
      note: '',
    },
  })

  const payerOptions = computed(() => {
    if (values.payerKind === 'APPLICANT') {
      return props.applicants.map((app) => ({
        value: app.userId,
        label: `${app.fullName} (${app.registrationNumber})`,
      }))
    }
    return props.students.map((stu) => ({
      value: stu.userId,
      label: `${stu.fullName?.trim() || stu.nis} (${stu.nis})`,
    }))
  })

  const semesterOptions = computed(() => {
    if (!values.academicYearId) return props.semesters
    return props.semesters.filter(
      (sem) => sem.academicYearId === values.academicYearId,
    )
  })

  const selectedFeePackage = computed(() =>
    values.feePackageId
      ? (feePackageById.value.get(values.feePackageId) ?? null)
      : null,
  )

  const selectedPackageTotal = computed(
    () =>
      selectedFeePackage.value?.items.reduce(
        (sum, item) => sum + item.amount,
        0,
      ) ?? 0,
  )

  watch(
    () => props.open,
    (isOpen) => {
      if (!isOpen) return
      const today = todayIsoDate()
      resetForm({
        values: {
          payerKind: PAYER_KINDS.STUDENT,
          payerUserId: '',
          mode: 'FEE_TYPE',
          feeTypeId: '',
          feePackageId: '',
          academicYearId: props.academicYears[0]?.id ?? '',
          semesterId: '',
          periodMonth: 'NONE',
          periodYear: Number(today.slice(0, 4)),
          issueDate: today,
          dueDate: '',
          isOpeningBalance: false,
          amount: 0,
          note: '',
        },
      })
    },
    { immediate: true },
  )

  function handleFeeTypeChange(nextValue: string | null | undefined) {
    const nextFeeTypeId = nextValue ?? ''
    setFieldValue('feeTypeId', nextFeeTypeId)
    if (!nextFeeTypeId) return
    const ft = feeTypeById.value.get(nextFeeTypeId)
    if (!ft) return
    setFieldValue('amount', ft.defaultAmount)
    if (ft.billingCycle === 'MONTHLY') {
      if (values.periodMonth === 'NONE') {
        const today = todayIsoDate()
        setFieldValue('periodMonth', String(Number(today.slice(5, 7))))
        setFieldValue('periodYear', Number(today.slice(0, 4)))
      }
    } else {
      setFieldValue('periodMonth', 'NONE')
    }
  }

  function handleAcademicYearChange(nextValue: AcceptableValue) {
    const nextYearId = typeof nextValue === 'string' ? nextValue : ''
    setFieldValue('academicYearId', nextYearId)
    if (
      values.semesterId &&
      !props.semesters.some(
        (sem) =>
          sem.id === values.semesterId && sem.academicYearId === nextYearId,
      )
    ) {
      setFieldValue('semesterId', '')
    }
  }

  function selectPayerKind(kind: StudentBillItem['payerKind']) {
    if (values.payerKind === kind) return
    setFieldValue('payerKind', kind)
    setFieldValue('payerUserId', '')
  }

  function selectMode(mode: 'FEE_TYPE' | 'FEE_PACKAGE') {
    if (values.mode === mode) return
    setFieldValue('mode', mode)
    if (mode === 'FEE_TYPE') {
      setFieldValue('feePackageId', '')
    } else {
      setFieldValue('feeTypeId', '')
      setFieldValue('amount', 0)
      setFieldValue('periodMonth', 'NONE')
    }
  }

  const onSubmit = handleSubmit((form) => {
    const selectedFt = form.feeTypeId
      ? feeTypeById.value.get(form.feeTypeId)
      : undefined
    const supportsPeriod =
      form.mode === 'FEE_TYPE' && selectedFt?.billingCycle !== 'ONE_TIME'
    const hasPeriod = supportsPeriod && form.periodMonth !== 'NONE'
    const includeAmountOverride =
      form.mode === 'FEE_TYPE' &&
      Number(form.amount) !== selectedFt?.defaultAmount

    onEmitSubmit({
      payerKind: form.payerKind,
      payerUserId: form.payerUserId,
      ...(form.mode === 'FEE_TYPE'
        ? {
            feeTypeId: form.feeTypeId,
            ...(includeAmountOverride ? { amount: Number(form.amount) } : {}),
          }
        : { feePackageId: form.feePackageId }),
      academicYearId: form.academicYearId,
      semesterId: form.semesterId || null,
      periodYear: hasPeriod ? Number(form.periodYear) : null,
      periodMonth: hasPeriod ? Number(form.periodMonth) : null,
      issueDate: form.issueDate,
      dueDate: form.dueDate || null,
      isOpeningBalance: form.isOpeningBalance,
      note: form.note?.trim() || null,
    })
  })

  return {
    values,
    setFieldValue,
    activeFeeTypeOptions,
    activeFeePackageOptions,
    payerOptions,
    semesterOptions,
    selectedFeePackage,
    selectedPackageTotal,
    handleFeeTypeChange,
    handleAcademicYearChange,
    selectPayerKind,
    selectMode,
    onSubmit,
  }
}
