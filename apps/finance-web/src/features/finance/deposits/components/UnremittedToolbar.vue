<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker, DateRangePicker, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { CASHIER_DEPOSIT_SOURCE_LABELS } from '../../shared/config'
import type {
  CashierDepositSourceType,
  DateRangeValue,
} from '../../shared/types'
import type { SelectedSourceBreakdown } from '../composables/useUnremittedSelection'

defineProps<{
  totalUnremittedAmount: number
  unremittedCount: number
  selectedCount: number
  selectedTotalAmount: number
  selectedBreakdown: SelectedSourceBreakdown
  canCreate: boolean
  createPending: boolean
  createError: string | null
}>()

const emit = defineEmits<{
  create: []
}>()

const sourceFilter = defineModel<'ALL' | CashierDepositSourceType>(
  'sourceFilter',
  { required: true },
)
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
const search = defineModel<string>('search', { required: true })
const depositDate = defineModel<string>('depositDate', { required: true })
const depositNote = defineModel<string>('depositNote', { required: true })

function clearDateRange() {
  dateRange.value = { start: '', end: '' }
}
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-3 rounded-md border bg-muted/20 p-3 lg:grid-cols-2">
      <div class="grid gap-3 sm:grid-cols-2">
        <div>
          <p class="text-xs text-muted-foreground">
            Total Kas Tunai Belum Disetor
          </p>
          <p class="text-base font-semibold tabular-nums">
            {{ formatRupiah(totalUnremittedAmount) }}
          </p>
          <p class="text-xs text-muted-foreground tabular-nums">
            {{ unremittedCount }} dokumen tunai
          </p>
        </div>
        <div>
          <p class="text-xs text-muted-foreground">
            Terpilih untuk Konsep Setor
          </p>
          <p class="text-base font-semibold text-primary tabular-nums">
            {{ formatRupiah(selectedTotalAmount) }}
          </p>
          <p class="text-xs text-muted-foreground tabular-nums">
            {{ selectedCount }} dokumen · Tagihan
            {{ formatRupiah(selectedBreakdown.billPayment) }} · Tabungan
            {{ formatRupiah(selectedBreakdown.savingsDeposit) }} · Kas Lain
            {{ formatRupiah(selectedBreakdown.cashInflow) }}
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-end justify-end gap-2">
        <div class="w-44">
          <Select
            v-model="sourceFilter"
            data-testid="unremitted-source-filter"
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Semua Sumber" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua Sumber</SelectItem>
              <SelectItem
                v-for="(label, key) in CASHIER_DEPOSIT_SOURCE_LABELS"
                :key="key"
                :value="key"
              >
                {{ label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="flex items-center gap-1.5">
          <div class="w-56">
            <DateRangePicker
              v-model="dateRange"
              placeholder="Rentang tanggal"
              data-testid="unremitted-date-range"
            />
          </div>
          <Button
            v-if="dateRange.start || dateRange.end"
            type="button"
            variant="ghost"
            size="sm"
            @click="clearDateRange"
          >
            Atur Ulang
          </Button>
        </div>

        <SearchInput
          v-model="search"
          class="w-full sm:w-52"
          label="Cari dokumen, nama, atau NIS"
        />
      </div>
    </div>

    <Alert
      v-if="createError"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ createError }}</AlertDescription>
    </Alert>

    <div
      v-if="canCreate"
      class="flex flex-wrap items-end gap-3 rounded-md border bg-card p-3"
    >
      <div class="w-44 space-y-1">
        <Label for="deposit-date-input">Tanggal Setor</Label>
        <DatePicker
          id="deposit-date-input"
          v-model="depositDate"
          :disabled="createPending"
        />
      </div>
      <div class="min-w-48 flex-1 space-y-1">
        <Label for="deposit-note-input">Catatan Setoran</Label>
        <Input
          id="deposit-note-input"
          v-model="depositNote"
          placeholder="Contoh: Setoran kas tunai loket hari ini"
          :disabled="createPending"
        />
      </div>
      <Button
        type="button"
        :disabled="createPending || selectedCount === 0"
        data-testid="create-deposit-button"
        @click="emit('create')"
      >
        {{ createPending ? 'Menyimpan...' : 'Buat Konsep Setor' }}
      </Button>
    </div>
  </div>
</template>
