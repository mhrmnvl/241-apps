<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Plus } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  AcademicYearRefItem,
  BudgetPlanItem,
  CreateBudgetPlanPayload,
  FundItem,
  TransactionCategoryItem,
  UpdateBudgetPlanPayload,
} from '../../shared/types'
import { useBudgetPlanForm } from '../composables/useBudgetPlanForm'
import BudgetPlanHeaderFields from './BudgetPlanHeaderFields.vue'
import BudgetPlanLineRow from './BudgetPlanLineRow.vue'

const props = defineProps<{
  open: boolean
  editing: BudgetPlanItem | null
  academicYears: AcademicYearRefItem[]
  funds: FundItem[]
  categories: TransactionCategoryItem[]
  submitting: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateBudgetPlanPayload]
  update: [id: string, payload: UpdateBudgetPlanPayload]
}>()

const {
  academicYearId,
  name,
  startDate,
  endDate,
  lines,
  validationError,
  operationalFunds,
  categoriesForFund,
  totals,
  addLine,
  removeLine,
  updateLine,
  handleLineAmountChange,
  handleSubmit,
} = useBudgetPlanForm(props, {
  onCreate: (payload) => emit('create', payload),
  onUpdate: (id, payload) => emit('update', id, payload),
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Draf RAPBM' : 'Buat Draf RAPBM Baru'"
    description="Tentukan tahun ajaran, periode berlaku, serta pagu per pos dana dan kategori. Pos Tabungan dikecualikan dari anggaran RAPBM."
    size="xl"
    data-testid="budget-form-dialog"
    :submit-label="editing ? 'Simpan Perubahan' : 'Simpan Draf'"
    submitting-label="Menyimpan..."
    submit-test-id="submit-budget-form"
    :submitting="submitting"
    @update:open="(val) => emit('update:open', val)"
    @submit="handleSubmit"
  >
    <Alert
      v-if="errorMessage || validationError"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>
        {{ errorMessage ?? validationError }}
      </AlertDescription>
    </Alert>

    <BudgetPlanHeaderFields
      v-model:academic-year-id="academicYearId"
      v-model:name="name"
      v-model:start-date="startDate"
      v-model:end-date="endDate"
      :academic-years="academicYears"
      :is-editing="Boolean(editing)"
      :submitting="submitting"
    />

    <div class="space-y-3">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h3 class="text-sm font-medium text-foreground">
          Baris Pagu Pos &amp; Kategori
        </h3>
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="submitting"
          data-testid="add-budget-line-button"
          @click="addLine"
        >
          <Plus aria-hidden="true" />
          Tambah Baris
        </Button>
      </div>

      <BudgetPlanLineRow
        v-for="(line, idx) in lines"
        :key="line._key"
        :index="idx"
        :line="line"
        :operational-funds="operationalFunds"
        :categories="categoriesForFund(line.fundId)"
        :can-remove="lines.length > 1"
        :submitting="submitting"
        @change-fund="(val) => updateLine(idx, { fundId: val, categoryId: '' })"
        @change-category="(val) => updateLine(idx, { categoryId: val })"
        @change-amount="(raw) => handleLineAmountChange(idx, raw)"
        @change-note="(val) => updateLine(idx, { note: val })"
        @remove="removeLine(idx)"
      />

      <div
        class="grid gap-3 rounded-md border bg-muted/30 p-3 text-sm sm:grid-cols-2"
      >
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground"> Total Target Pemasukan </span>
          <span class="font-semibold tabular-nums">
            {{ formatRupiah(totals.inflow) }}
          </span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground"> Total Pagu Pengeluaran </span>
          <span class="font-semibold tabular-nums">
            {{ formatRupiah(totals.outflow) }}
          </span>
        </div>
      </div>
    </div>
  </FormDialog>
</template>
