import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { PAYER_KINDS } from '../../shared/config'
import { toAccountingDateInput, todayIsoDate } from '../../shared/format'
import type {
  ApplicantRefItem,
  CreateConcessionPayload,
  FeeTypeItem,
  StudentBillItem,
  StudentFeeConcessionItem,
  StudentRefItem,
  UpdateConcessionPayload,
} from '../../shared/types'
import { concessionFormSchema } from '../schemas/feeConfigSchemas'
import type { PayerLookupDisplay } from './useFeeConfigs'

interface ConcessionFormProps {
  open: boolean
  feeTypes: FeeTypeItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
  payersByUserId: ReadonlyMap<string, PayerLookupDisplay>
  editing: StudentFeeConcessionItem | null
}

export function useConcessionForm(
  props: ConcessionFormProps,
  callbacks: {
    onCreate: (payload: CreateConcessionPayload) => void
    onUpdate: (payload: { id: string; data: UpdateConcessionPayload }) => void
  },
) {
  const feeTypeOptions = computed(() =>
    props.feeTypes
      .filter((ft) => ft.isActive || ft.id === props.editing?.feeTypeId)
      .map((ft) => ({
        value: ft.id,
        label: `${ft.code} - ${ft.name}`,
      })),
  )

  const { handleSubmit, resetForm, values, setFieldValue } = useForm({
    validationSchema: concessionFormSchema,
    initialValues: {
      payerKind: PAYER_KINDS.STUDENT,
      userId: '',
      feeTypeId: '',
      discountType: 'PERCENTAGE' as StudentFeeConcessionItem['discountType'],
      discountValue: 0,
      effectiveFrom: todayIsoDate(),
      effectiveTo: '',
      reason: '',
      isActive: true,
    },
  })

  const userOptions = computed(() => {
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

  watch(
    () => [props.open, props.editing] as const,
    ([isOpen, editing]) => {
      if (!isOpen) return
      const resolvedKind = editing
        ? (props.payersByUserId.get(editing.userId)?.kind ??
          PAYER_KINDS.STUDENT)
        : PAYER_KINDS.STUDENT
      resetForm({
        values: {
          payerKind: resolvedKind,
          userId: editing?.userId ?? '',
          feeTypeId: editing?.feeTypeId ?? '',
          discountType: editing?.discountType ?? 'PERCENTAGE',
          discountValue: editing?.discountValue ?? 0,
          effectiveFrom: editing
            ? toAccountingDateInput(editing.effectiveFrom)
            : todayIsoDate(),
          effectiveTo: editing?.effectiveTo
            ? toAccountingDateInput(editing.effectiveTo)
            : '',
          reason: editing?.reason ?? '',
          isActive: editing?.isActive ?? true,
        },
      })
    },
    { immediate: true },
  )

  function selectPayerKind(kind: StudentBillItem['payerKind']) {
    if (props.editing || values.payerKind === kind) return
    setFieldValue('payerKind', kind)
    setFieldValue('userId', '')
  }

  const onSubmit = handleSubmit((form) => {
    if (props.editing) {
      callbacks.onUpdate({
        id: props.editing.id,
        data: {
          discountType: form.discountType,
          discountValue: Number(form.discountValue),
          effectiveFrom: form.effectiveFrom,
          effectiveTo: form.effectiveTo || null,
          reason: form.reason.trim(),
          isActive: form.isActive,
        },
      })
      return
    }

    callbacks.onCreate({
      userId: form.userId,
      feeTypeId: form.feeTypeId,
      discountType: form.discountType,
      discountValue: Number(form.discountValue),
      effectiveFrom: form.effectiveFrom,
      effectiveTo: form.effectiveTo || null,
      reason: form.reason.trim(),
      isActive: form.isActive,
    })
  })

  return {
    values,
    setFieldValue,
    feeTypeOptions,
    userOptions,
    selectPayerKind,
    onSubmit,
  }
}
