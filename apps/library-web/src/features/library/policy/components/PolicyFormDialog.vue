<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { BORROWER_TYPE_LABELS } from '@/shared/labels'
import { policyFormSchema } from '../schemas/policySchema'
import type { BorrowerType, LibraryPolicy, UpdatePolicyInput } from '../types'
import PolicyFormFields from './PolicyFormFields.vue'

const props = defineProps<{
  open: boolean
  policy: LibraryPolicy | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { borrowerType: BorrowerType; data: UpdatePolicyInput }]
}>()

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: policyFormSchema,
  initialValues: {
    maxActiveLoans: 3,
    loanDurationDays: 7,
    maxRenewals: 1,
    renewalDurationDays: 7,
    dailyFineRupiah: 500,
    blockBorrowOnOverdue: true,
    blockBorrowOnUnpaidFine: false,
  },
})

watch(
  () => [props.open, props.policy] as const,
  ([isOpen, policy]) => {
    if (!isOpen || !policy) return
    resetForm({
      values: {
        maxActiveLoans: policy.maxActiveLoans,
        loanDurationDays: policy.loanDurationDays,
        maxRenewals: policy.maxRenewals,
        renewalDurationDays: policy.renewalDurationDays,
        dailyFineRupiah: policy.dailyFineRupiah,
        blockBorrowOnOverdue: policy.blockBorrowOnOverdue,
        blockBorrowOnUnpaidFine: policy.blockBorrowOnUnpaidFine,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.policy) return
  emit('submit', { borrowerType: props.policy.borrowerType, data: form })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Ubah Kebijakan ${policy ? BORROWER_TYPE_LABELS[policy.borrowerType] : ''}`"
    description="Atur batas kuota, durasi peminjaman, tarif denda harian, dan aturan pemblokiran."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <PolicyFormFields
      :block-borrow-on-overdue="values.blockBorrowOnOverdue"
      :block-borrow-on-unpaid-fine="values.blockBorrowOnUnpaidFine"
      :disabled="submitting"
      @update:block-borrow-on-overdue="
        setFieldValue('blockBorrowOnOverdue', $event)
      "
      @update:block-borrow-on-unpaid-fine="
        setFieldValue('blockBorrowOnUnpaidFine', $event)
      "
    />
  </FormDialog>
</template>
