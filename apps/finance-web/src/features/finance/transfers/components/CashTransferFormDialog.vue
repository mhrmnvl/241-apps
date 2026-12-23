<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { useForm } from '@mts241alikhlash/ui/form'
import type {
  CashAccountItem,
  CreateCashTransferPayload,
  FundItem,
} from '../../shared/types'
import { cashTransferSchema } from '../schemas/transferSchema'
import CashTransferFields from './CashTransferFields.vue'

const props = defineProps<{
  open: boolean
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateCashTransferPayload]
}>()

const cashAccountOptions = computed(() =>
  props.cashAccounts
    .filter((item) => item.isActive)
    .map((item) => ({ value: item.id, label: `${item.code} - ${item.name}` })),
)

const fundOptions = computed(() =>
  props.funds
    .filter((fund) => fund.isActive)
    .map((fund) => ({ value: fund.id, label: `${fund.code} - ${fund.name}` })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: cashTransferSchema,
  initialValues: {
    transferDate: todayWib(),
    fromCashAccountId: '',
    toCashAccountId: '',
    fundId: '',
    amount: 0,
    description: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        transferDate: todayWib(),
        fromCashAccountId: '',
        toCashAccountId: '',
        fundId: '',
        amount: 0,
        description: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', {
    transferDate: form.transferDate,
    fromCashAccountId: form.fromCashAccountId,
    toCashAccountId: form.toCashAccountId,
    fundId: form.fundId,
    amount: Number(form.amount),
    description: form.description.trim(),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Pindah Kas"
    description="Pindahkan saldo antar akun kas atau rekening bank dalam satu pos dana."
    size="xl"
    two-columns
    data-testid="cash-transfer-form-dialog"
    submit-label="Simpan"
    submitting-label="Memposting..."
    submit-test-id="submit-cash-transfer"
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
      class="sm:col-span-2"
    >
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <CashTransferFields
      :cash-account-options="cashAccountOptions"
      :fund-options="fundOptions"
      :submitting="submitting"
    />
  </FormDialog>
</template>
