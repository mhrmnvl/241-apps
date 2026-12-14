<script setup lang="ts">
import { Trash2 } from '@lucide/vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { FundItem, TransactionCategoryItem } from '../../shared/types'
import type { BudgetLineDraft } from '../schemas/budgetSchema'

defineProps<{
  index: number
  line: BudgetLineDraft
  operationalFunds: FundItem[]
  categories: TransactionCategoryItem[]
  canRemove: boolean
  submitting: boolean
}>()

const emit = defineEmits<{
  changeFund: [fundId: string]
  changeCategory: [categoryId: string]
  changeAmount: [raw: string | number | null | undefined]
  changeNote: [note: string]
  remove: []
}>()
</script>

<template>
  <div
    class="grid gap-3 rounded-md border p-3 sm:grid-cols-[1fr_1fr_11rem_auto] sm:items-end"
  >
    <FloatingLabelField
      label="Pos Dana"
      :for="`budget-line-fund-${index}`"
      required
      floating
    >
      <Select
        :model-value="line.fundId"
        :disabled="submitting"
        :data-testid="`budget-line-fund-${index}`"
        @update:model-value="(val) => emit('changeFund', String(val ?? ''))"
      >
        <SelectTrigger
          :id="`budget-line-fund-${index}`"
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
      label="Kategori"
      :for="`budget-line-category-${index}`"
      required
      floating
    >
      <Select
        :model-value="line.categoryId"
        :disabled="submitting || !line.fundId"
        :data-testid="`budget-line-category-${index}`"
        @update:model-value="(val) => emit('changeCategory', String(val ?? ''))"
      >
        <SelectTrigger
          :id="`budget-line-category-${index}`"
          class="w-full"
        >
          <SelectValue placeholder="Pilih kategori..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="cat in categories"
            :key="cat.id"
            :value="cat.id"
          >
            {{ cat.code }} - {{ cat.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Pagu (Rp)"
      :for="`budget-line-amount-${index}`"
      required
      floating
    >
      <FormattedNumberInput
        :id="`budget-line-amount-${index}`"
        :model-value="line.plannedAmount"
        prefix="Rp "
        thousands
        numeric
        :disabled="submitting"
        :data-testid="`budget-line-amount-${index}`"
        @update:model-value="(val) => emit('changeAmount', val)"
      />
    </FloatingLabelField>

    <Button
      v-if="canRemove"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="submitting"
      :aria-label="`Hapus baris anggaran ${index + 1}`"
      @click="emit('remove')"
    >
      <Trash2
        class="text-destructive"
        aria-hidden="true"
      />
    </Button>

    <div class="sm:col-span-4">
      <FloatingLabelField
        label="Catatan Baris (Opsional)"
        :for="`budget-line-note-${index}`"
        :floating="Boolean(line.note)"
      >
        <Input
          :id="`budget-line-note-${index}`"
          :model-value="line.note"
          placeholder="Keterangan singkat..."
          :disabled="submitting"
          @update:model-value="(val) => emit('changeNote', String(val ?? ''))"
        />
      </FloatingLabelField>
    </div>
  </div>
</template>
