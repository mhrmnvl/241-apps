import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useForm } from '@mts241alikhlash/ui/form'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { PAYER_KINDS } from '../../shared/config'
import {
  paymentFormSchema,
  validatePaymentAllocations,
} from '../schemas/paymentSchema'
import type {
  ActivityGroupKey,
  PayableActivityGroup,
} from '../utils/activityGroup'
import { usePaymentFormQueries } from './usePaymentFormQueries'
import { usePaymentProofFile } from './usePaymentProofFile'
import { usePaymentsMutations } from './usePaymentsMutations'

export function usePaymentForm() {
  const route = useRoute()
  const router = useRouter()

  const initialPayerKind =
    route.query.payerKind === PAYER_KINDS.APPLICANT
      ? PAYER_KINDS.APPLICANT
      : PAYER_KINDS.STUDENT
  const initialPayerUserId =
    typeof route.query.payerUserId === 'string' ? route.query.payerUserId : ''

  const { handleSubmit, values, setFieldValue } = useForm({
    validationSchema: paymentFormSchema,
    initialValues: {
      payerKind: initialPayerKind,
      payerUserId: initialPayerUserId,
      paymentDate: todayWib(),
      cashAccountId: '',
      paymentMethod: 'CASH' as 'CASH' | 'TRANSFER',
      note: '',
    },
  })

  const selectedPayerUserId = computed(() => values.payerUserId || '')
  const queries = usePaymentFormQueries(selectedPayerUserId)
  const { createMutation } = usePaymentsMutations()
  const { proofFile, proofError, handleProofChange, clearProof } =
    usePaymentProofFile()

  const allocations = ref<Record<string, number>>({})
  const allocationSubmitted = ref(false)
  const formError = ref<string | null>(null)
  const receiptPaymentId = ref<string | null>(null)
  const receiptOpen = ref(false)
  const selectedActivityGroup = ref<'ALL' | ActivityGroupKey>('ALL')
  const quickIssueOpen = ref(false)

  watch(
    queries.defaultCashAccountId,
    (nextDefault) => {
      if (!values.cashAccountId && nextDefault) {
        setFieldValue('cashAccountId', nextDefault, false)
      }
    },
    { immediate: true },
  )

  const payerOptions = computed(() => {
    if (values.payerKind === PAYER_KINDS.APPLICANT) {
      return queries.applicants.value.map((applicant) => ({
        value: applicant.userId,
        label: `${applicant.fullName} (${applicant.registrationNumber})`,
      }))
    }
    return queries.students.value.map((student) => ({
      value: student.userId,
      label: `${student.fullName?.trim() || student.nis} (${student.nis})`,
    }))
  })

  const selectedPayerLabel = computed(
    () =>
      payerOptions.value.find((opt) => opt.value === selectedPayerUserId.value)
        ?.label ?? '',
  )

  const visibleActivityGroups = computed(() => {
    if (selectedActivityGroup.value === 'ALL') {
      return queries.payableActivityGroups.value
    }
    return queries.payableActivityGroups.value.filter(
      (group) => group.key === selectedActivityGroup.value,
    )
  })

  watch(queries.payableActivityGroups, (groups) => {
    if (
      selectedActivityGroup.value !== 'ALL' &&
      !groups.some((group) => group.key === selectedActivityGroup.value)
    ) {
      selectedActivityGroup.value = 'ALL'
    }
  })

  const allocationValidation = computed(() =>
    validatePaymentAllocations(
      allocations.value,
      queries.payableItemsById.value,
    ),
  )

  const isSubmitting = computed(() => createMutation.isPending.value)

  function goBack() {
    void router.push({ name: 'finance-payments' })
  }

  function handlePayerKindChange(nextValue: AcceptableValue) {
    const nextKind =
      nextValue === PAYER_KINDS.APPLICANT
        ? PAYER_KINDS.APPLICANT
        : PAYER_KINDS.STUDENT
    if (values.payerKind === nextKind) return
    setFieldValue('payerKind', nextKind, false)
    setFieldValue('payerUserId', '', false)
    allocations.value = {}
    allocationSubmitted.value = false
    selectedActivityGroup.value = 'ALL'
  }

  function handlePayerChange(nextUserId: string | null | undefined) {
    setFieldValue('payerUserId', nextUserId ?? '')
    allocations.value = {}
    allocationSubmitted.value = false
    selectedActivityGroup.value = 'ALL'
  }

  function handlePaymentMethodChange(nextValue: AcceptableValue) {
    if (nextValue === 'CASH' || nextValue === 'TRANSFER') {
      setFieldValue('paymentMethod', nextValue)
    }
  }

  function setItemAllocation(payload: {
    itemId: string
    value: string | number | null | undefined
  }) {
    const numeric = Number(payload.value) || 0
    allocations.value = {
      ...allocations.value,
      [payload.itemId]: numeric > 0 ? numeric : 0,
    }
  }

  function fillGroupRemaining(group: PayableActivityGroup) {
    const next = { ...allocations.value }
    for (const entry of group.entries) {
      next[entry.item.id] = entry.item.remainingAmount
    }
    allocations.value = next
  }

  function fillAllRemaining() {
    const next = { ...allocations.value }
    for (const bill of queries.payableBills.value) {
      for (const item of bill.items) {
        if (!item.isVoided && item.remainingAmount > 0) {
          next[item.id] = item.remainingAmount
        }
      }
    }
    allocations.value = next
  }

  function openReceipt(paymentId: string) {
    receiptPaymentId.value = paymentId
    receiptOpen.value = true
  }

  const onSubmit = handleSubmit(async (form) => {
    allocationSubmitted.value = true
    if (proofError.value || !allocationValidation.value.valid) return
    formError.value = null
    try {
      const result = await createMutation.mutateAsync({
        payload: {
          payerUserId: form.payerUserId,
          paymentDate: form.paymentDate,
          cashAccountId: form.cashAccountId,
          paymentMethod: form.paymentMethod,
          allocations: allocationValidation.value.entries,
          note: form.note?.trim() || null,
        },
        proofFile: proofFile.value,
      })
      allocations.value = {}
      allocationSubmitted.value = false
      clearProof()
      setFieldValue('note', '', false)
      openReceipt(result.payment.id)
    } catch (error: unknown) {
      formError.value = readServiceError(
        error,
        'Gagal mencatat pembayaran loket.',
      )
    }
  })

  return {
    values,
    selectedPayerUserId,
    selectedPayerLabel,
    payerOptions,
    queries,
    allocations,
    allocationSubmitted,
    allocationValidation,
    visibleActivityGroups,
    selectedActivityGroup,
    proofFile,
    proofError,
    formError,
    receiptPaymentId,
    receiptOpen,
    quickIssueOpen,
    isSubmitting,
    goBack,
    handlePayerKindChange,
    handlePayerChange,
    handlePaymentMethodChange,
    setItemAllocation,
    fillGroupRemaining,
    fillAllRemaining,
    handleProofChange,
    clearProof,
    openReceipt,
    onSubmit,
  }
}
