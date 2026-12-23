<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Plus, Trash2 } from '@lucide/vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { FundItem } from '../../shared/types'
import type { PayrollAllocationRowState } from '../schemas/payrollSchema'

defineProps<{
  allocations: PayrollAllocationRowState[]
  operationalFunds: FundItem[]
  targetAbsDelta: number
  allocationTotal: number
  difference: number
  submitting: boolean
}>()

const emit = defineEmits<{
  addRow: []
  removeRow: [index: number]
  updateFund: [index: number, fundId: string]
  updateAmount: [index: number, value: string | number | null | undefined]
}>()
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <h3 class="text-sm font-medium text-foreground">
          Alokasi per Pos Dana Operasional
        </h3>
        <p class="text-xs text-muted-foreground">
          Pos Tabungan dikecualikan. Total alokasi wajib tepat
          {{ formatRupiah(targetAbsDelta) }}.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="submitting"
        data-testid="add-payroll-allocation"
        @click="emit('addRow')"
      >
        <Plus aria-hidden="true" />
        Tambah Pos
      </Button>
    </div>

    <div
      v-for="(row, idx) in allocations"
      :key="row._key"
      class="grid gap-3 rounded-md border p-3 sm:grid-cols-[1fr_12rem_auto] sm:items-end"
    >
      <FloatingLabelField
        label="Pos Dana"
        :for="`payroll-alloc-fund-${idx}`"
        required
        floating
      >
        <Select
          :model-value="row.fundId"
          :disabled="submitting"
          :data-testid="`payroll-alloc-fund-${idx}`"
          @update:model-value="
            (val) => emit('updateFund', idx, String(val ?? ''))
          "
        >
          <SelectTrigger
            :id="`payroll-alloc-fund-${idx}`"
            class="w-full"
          >
            <SelectValue placeholder="Pilih pos..." />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="fund in operationalFunds"
              :key="fund.id"
              :value="fund.id"
            >
              {{ fund.code }} - {{ fund.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <FloatingLabelField
        label="Nominal Alokasi"
        :for="`payroll-alloc-amount-${idx}`"
        required
        floating
      >
        <FormattedNumberInput
          :id="`payroll-alloc-amount-${idx}`"
          :model-value="row.amount"
          prefix="Rp "
          thousands
          numeric
          :disabled="submitting"
          :data-testid="`payroll-alloc-amount-${idx}`"
          @update:model-value="(val) => emit('updateAmount', idx, val)"
        />
      </FloatingLabelField>

      <Button
        v-if="allocations.length > 1"
        type="button"
        variant="ghost"
        size="icon"
        :disabled="submitting"
        :aria-label="`Hapus baris alokasi ${idx + 1}`"
        :data-testid="`remove-payroll-allocation-${idx}`"
        @click="emit('removeRow', idx)"
      >
        <Trash2
          class="text-destructive"
          aria-hidden="true"
        />
      </Button>
    </div>

    <div
      class="flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 px-3 py-2 text-sm"
    >
      <span>Total Alokasi:</span>
      <div class="flex items-center gap-3 tabular-nums">
        <span
          class="font-semibold"
          :class="difference === 0 ? 'text-foreground' : 'text-destructive'"
        >
          {{ formatRupiah(allocationTotal) }}
        </span>
        <span
          v-if="difference !== 0"
          class="text-xs text-destructive"
        >
          Selisih {{ formatRupiah(difference) }}
        </span>
      </div>
    </div>
  </div>
</template>
