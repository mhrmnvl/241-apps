<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Plus } from '@lucide/vue'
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
  <Dialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <DialogContent
      size="xl"
      data-testid="budget-form-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Edit Draf RAPBM' : 'Buat Draf RAPBM Baru' }}
        </DialogTitle>
        <DialogDescription>
          Tentukan tahun ajaran, periode berlaku, serta pagu per pos dana dan
          kategori. Pos Tabungan dikecualikan dari anggaran RAPBM.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="handleSubmit"
      >
        <DialogBody class="space-y-4">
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
              @change-fund="
                (val) => updateLine(idx, { fundId: val, categoryId: '' })
              "
              @change-category="(val) => updateLine(idx, { categoryId: val })"
              @change-amount="(raw) => handleLineAmountChange(idx, raw)"
              @change-note="(val) => updateLine(idx, { note: val })"
              @remove="removeLine(idx)"
            />

            <div
              class="grid gap-3 rounded-md border bg-muted/30 p-3 text-sm sm:grid-cols-2"
            >
              <div class="flex items-center justify-between gap-2">
                <span class="text-muted-foreground">
                  Total Target Pemasukan
                </span>
                <span class="font-semibold tabular-nums">
                  {{ formatRupiah(totals.inflow) }}
                </span>
              </div>
              <div class="flex items-center justify-between gap-2">
                <span class="text-muted-foreground">
                  Total Pagu Pengeluaran
                </span>
                <span class="font-semibold tabular-nums">
                  {{ formatRupiah(totals.outflow) }}
                </span>
              </div>
            </div>
          </div>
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
            data-testid="submit-budget-form"
          >
            {{
              submitting
                ? 'Menyimpan...'
                : editing
                  ? 'Simpan Perubahan'
                  : 'Simpan Draf'
            }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
