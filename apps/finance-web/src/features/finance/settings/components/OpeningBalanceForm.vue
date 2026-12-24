<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type {
  AccountItem,
  CashAccountItem,
  FundItem,
  PostOpeningBalancePayload,
} from '../../shared/types'
import {
  buildOpeningAccountOptions,
  buildOperationalFundOptions,
  computeOpeningBalanceTotals,
  createEmptyOpeningLine,
  createOpeningBalanceSchema,
  toOpeningBalancePayload,
} from '../schemas/openingBalanceSchema'
import OpeningBalanceLineRow from './OpeningBalanceLineRow.vue'
import OpeningBalanceSummaryBar from './OpeningBalanceSummaryBar.vue'

const props = defineProps<{
  accounts: AccountItem[]
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  submit: [payload: PostOpeningBalancePayload]
}>()

let nextKey = 0
function createLineKey(): string {
  nextKey += 1
  return `ob-line-${nextKey}`
}

const accountsById = computed(
  () => new Map(props.accounts.map((item) => [item.id, item])),
)
const fundsById = computed(
  () => new Map(props.funds.map((item) => [item.id, item])),
)
const cashCoaAccountIds = computed(
  () => new Set(props.cashAccounts.map((item) => item.coaAccountId)),
)
const accountOptions = computed(() =>
  buildOpeningAccountOptions(props.accounts),
)
const operationalFundOptions = computed(() =>
  buildOperationalFundOptions(props.funds),
)

const validationSchema = createOpeningBalanceSchema(() => ({
  accountsById: accountsById.value,
  fundsById: fundsById.value,
  cashCoaAccountIds: cashCoaAccountIds.value,
}))

const lineKeys = ref<string[]>([createLineKey(), createLineKey()])

const { handleSubmit, values, errors, resetForm, setFieldValue } = useForm({
  validationSchema,
  initialValues: {
    entryDate: todayWib(),
    description: '',
    lines: [createEmptyOpeningLine(), createEmptyOpeningLine()],
  },
})

function addLine() {
  lineKeys.value = [...lineKeys.value, createLineKey()]
  setFieldValue(
    'lines',
    [...(values.lines ?? []), createEmptyOpeningLine()],
    false,
  )
}

function removeLine(index: number) {
  if ((values.lines ?? []).length <= 2) return
  lineKeys.value = lineKeys.value.filter((_, idx) => idx !== index)
  setFieldValue(
    'lines',
    (values.lines ?? []).filter((_, idx) => idx !== index),
    false,
  )
}

const totals = computed(() => computeOpeningBalanceTotals(values.lines ?? []))

const onSubmit = handleSubmit((form) => {
  emit('submit', toOpeningBalancePayload(form))
})

function resetEntry() {
  lineKeys.value = [createLineKey(), createLineKey()]
  resetForm({
    values: {
      entryDate: todayWib(),
      description: '',
      lines: [createEmptyOpeningLine(), createEmptyOpeningLine()],
    },
  })
}

defineExpose({ resetEntry })
</script>

<template>
  <form
    class="space-y-4"
    data-testid="opening-balance-form"
    @submit.prevent="onSubmit"
  >
    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <div class="grid gap-4 sm:grid-cols-2">
      <FloatingField
        v-slot="{ value, handleChange }"
        name="entryDate"
        label="Tanggal Saldo Awal"
        required
        always-float
      >
        <FormControl>
          <DatePicker
            :model-value="typeof value === 'string' ? value : ''"
            allow-future-dates
            :disabled="submitting"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="description"
        label="Keterangan"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            name="description"
            :disabled="submitting"
          />
        </FormControl>
      </FloatingField>
    </div>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Baris Akun Saldo Awal</CardTitle>
        <Button
          type="button"
          class="shrink-0"
          :disabled="submitting"
          data-testid="add-opening-line"
          @click="addLine"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-3"
      >
        <OpeningBalanceLineRow
          v-for="(key, index) in lineKeys"
          :key="key"
          :index="index"
          :account-options="accountOptions"
          :fund-options="operationalFundOptions"
          :fund-required="
            cashCoaAccountIds.has(values.lines?.[index]?.accountId ?? '')
          "
          :can-remove="lineKeys.length > 2"
          :disabled="submitting"
          @remove="removeLine(index)"
        />

        <OpeningBalanceSummaryBar
          :total-debit="totals.totalDebit"
          :total-credit="totals.totalCredit"
          :is-balanced="totals.isBalanced"
        />

        <Alert
          v-if="
            errors.lines &&
            errors.lines !== 'Total Debit harus sama dengan Total Kredit.'
          "
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errors.lines }}</AlertDescription>
        </Alert>
      </CardContent>
    </Card>

    <div class="flex items-center justify-end gap-2">
      <Button
        type="button"
        variant="outline"
        :disabled="submitting"
        @click="resetEntry"
      >
        Atur Ulang
      </Button>
      <Button
        type="submit"
        :disabled="submitting"
        data-testid="submit-opening-balance"
      >
        {{ submitting ? 'Memposting...' : 'Posting' }}
      </Button>
    </div>
  </form>
</template>
