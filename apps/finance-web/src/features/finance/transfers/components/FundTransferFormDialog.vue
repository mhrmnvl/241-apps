<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { useForm } from '@mts241alikhlash/ui/form'
import { isOperationalFund } from '../../shared/format'
import type {
  CashAccountItem,
  CreateFundTransferPayload,
  FundItem,
} from '../../shared/types'
import { createFundTransferSchema } from '../schemas/transferSchema'
import FundTransferFields from './FundTransferFields.vue'

const props = defineProps<{
  open: boolean
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateFundTransferPayload]
}>()

const fundsById = computed(
  () => new Map(props.funds.map((fund) => [fund.id, fund])),
)

const cashAccountOptions = computed(() =>
  props.cashAccounts
    .filter((item) => item.isActive)
    .map((item) => ({ value: item.id, label: `${item.code} - ${item.name}` })),
)

const operationalFundOptions = computed(() =>
  props.funds
    .filter((fund) => fund.isActive && isOperationalFund(fund))
    .map((fund) => ({ value: fund.id, label: `${fund.code} - ${fund.name}` })),
)

const schema = createFundTransferSchema(() => fundsById.value)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: {
    transferDate: todayWib(),
    cashAccountId: '',
    fromFundId: '',
    toFundId: '',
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
        cashAccountId: '',
        fromFundId: '',
        toFundId: '',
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
    cashAccountId: form.cashAccountId,
    fromFundId: form.fromFundId,
    toFundId: form.toFundId,
    amount: Number(form.amount),
    description: form.description.trim(),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Pindah Pos"
    description="Pindahkan atau subsidikan saldo antar pos dana operasional."
    size="xl"
    two-columns
    data-testid="fund-transfer-form-dialog"
    submit-label="Simpan"
    submitting-label="Memposting..."
    submit-test-id="submit-fund-transfer"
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

    <FundTransferFields
      :cash-account-options="cashAccountOptions"
      :operational-fund-options="operationalFundOptions"
      :submitting="submitting"
    />
  </FormDialog>
</template>
