<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody, DialogFooter } from '@mts241alikhlash/ui/dialog'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { computeDebitCreditTotals } from '../../shared/format'
import type {
  AccountItem,
  CashAccountItem,
  FundItem,
  PostManualJournalPayload,
} from '../../shared/types'
import {
  buildJournalAccountOptions,
  buildJournalFundOptions,
  createEmptyManualJournalLine,
  createManualJournalSchema,
  toManualJournalPayload,
} from '../schemas/journalSchema'
import ManualJournalLineRow from './ManualJournalLineRow.vue'
import ManualJournalSummaryBar from './ManualJournalSummaryBar.vue'

const props = defineProps<{
  accounts: AccountItem[]
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  cancel: []
  submit: [payload: PostManualJournalPayload]
}>()

let nextKey = 0
function createLineKey(): string {
  nextKey += 1
  return `mj-line-${nextKey}`
}

const cashCoaAccountIds = computed(
  () => new Set(props.cashAccounts.map((item) => item.coaAccountId)),
)
const accountOptions = computed(() =>
  buildJournalAccountOptions(props.accounts),
)
const fundOptions = computed(() => buildJournalFundOptions(props.funds))

const validationSchema = createManualJournalSchema(() => ({
  cashCoaAccountIds: cashCoaAccountIds.value,
}))

const lineKeys = ref<string[]>([createLineKey(), createLineKey()])

const { handleSubmit, values, errors, setFieldValue } = useForm({
  validationSchema,
  initialValues: {
    entryDate: todayWib(),
    description: '',
    lines: [createEmptyManualJournalLine(), createEmptyManualJournalLine()],
  },
})

function addLine() {
  lineKeys.value = [...lineKeys.value, createLineKey()]
  setFieldValue(
    'lines',
    [...(values.lines ?? []), createEmptyManualJournalLine()],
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

const totals = computed(() => computeDebitCreditTotals(values.lines ?? []))

const canSubmit = computed(
  () =>
    !props.submitting &&
    (values.lines?.length ?? 0) >= 2 &&
    totals.value.isBalanced,
)

const onSubmit = handleSubmit((form) => {
  emit('submit', toManualJournalPayload(form))
})
</script>

<template>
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

      <div class="grid gap-4 sm:grid-cols-2">
        <FloatingField
          v-slot="{ value, handleChange }"
          name="entryDate"
          label="Tanggal Jurnal"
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
          label="Uraian Jurnal"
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

      <div class="space-y-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="font-medium text-foreground">Baris Jurnal</span>
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            data-testid="add-journal-line"
            @click="addLine"
          >
            <Plus aria-hidden="true" />
            Tambah Baris
          </Button>
        </div>

        <ManualJournalLineRow
          v-for="(key, index) in lineKeys"
          :key="key"
          :index="index"
          :account-options="accountOptions"
          :fund-options="fundOptions"
          :fund-required="
            cashCoaAccountIds.has(values.lines?.[index]?.accountId ?? '')
          "
          :can-remove="lineKeys.length > 2"
          :disabled="submitting"
          @remove="removeLine(index)"
        />
      </div>

      <ManualJournalSummaryBar
        :total-debit="totals.totalDebit"
        :total-credit="totals.totalCredit"
        :is-balanced="totals.isBalanced"
      />

      <Alert
        v-if="errors.lines"
        variant="destructive"
        role="alert"
      >
        <AlertDescription>{{ errors.lines }}</AlertDescription>
      </Alert>
    </DialogBody>

    <DialogFooter
      standard
      class="justify-between"
    >
      <Button
        type="button"
        variant="outline"
        :disabled="submitting"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <Button
        type="submit"
        :disabled="!canSubmit"
        data-testid="submit-manual-journal"
      >
        {{ submitting ? 'Memposting...' : 'Posting Jurnal' }}
      </Button>
    </DialogFooter>
  </form>
</template>
