<script setup lang="ts">
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          Ubah Kebijakan
          {{ policy ? BORROWER_TYPE_LABELS[policy.borrowerType] : '' }}
        </DialogTitle>
        <DialogDescription>
          Atur batas kuota, durasi peminjaman, tarif denda harian, dan aturan
          pemblokiran.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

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
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
