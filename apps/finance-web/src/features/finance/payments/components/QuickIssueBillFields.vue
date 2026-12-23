<script setup lang="ts">
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { useId } from 'vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type {
  FeePackageItem,
  FeeTypeItem,
  SemesterRefItem,
} from '../../shared/types'

defineProps<{
  mode: 'FEE_TYPE' | 'FEE_PACKAGE'
  feeTypes: FeeTypeItem[]
  activeFeeTypes: FeeTypeItem[]
  activeFeePackages: FeePackageItem[]
  selectedFeeType: FeeTypeItem | null
  selectedFeePackage: FeePackageItem | null
  filteredSemesters: SemesterRefItem[]
  disabled?: boolean
}>()

const feeTypeId = defineModel<string>('feeTypeId', { required: true })
const feePackageId = defineModel<string>('feePackageId', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const periodMonth = defineModel<string>('periodMonth', { required: true })
const periodYear = defineModel<number>('periodYear', { required: true })
const amount = defineModel<number>('amount', { required: true })

const feeTypeSelectId = useId()
const packageSelectId = useId()
const semesterSelectId = useId()
const monthSelectId = useId()
const periodYearInputId = useId()
const amountInputId = useId()
</script>

<template>
  <template v-if="mode === 'FEE_TYPE'">
    <div class="space-y-1.5">
      <Label :for="feeTypeSelectId">Jenis Biaya / Kegiatan</Label>
      <Select
        v-model="feeTypeId"
        :disabled="disabled"
        data-testid="quick-issue-fee-type-select"
      >
        <SelectTrigger
          :id="feeTypeSelectId"
          class="w-full"
        >
          <SelectValue placeholder="Pilih jenis biaya" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="ft in activeFeeTypes"
            :key="ft.id"
            :value="ft.id"
          >
            {{ ft.code }} - {{ ft.name }} ({{ formatRupiah(ft.defaultAmount) }})
          </SelectItem>
        </SelectContent>
      </Select>
    </div>

    <div
      v-if="selectedFeeType?.billingCycle === 'MONTHLY'"
      class="grid gap-3 sm:grid-cols-2"
    >
      <div class="space-y-1.5">
        <Label :for="monthSelectId">Bulan</Label>
        <Select
          v-model="periodMonth"
          :disabled="disabled"
        >
          <SelectTrigger
            :id="monthSelectId"
            class="w-full"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="(label, idx) in MONTH_NAMES"
              :key="label"
              :value="String(idx + 1)"
            >
              {{ label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
      <div class="space-y-1.5">
        <Label :for="periodYearInputId">Tahun</Label>
        <Input
          :id="periodYearInputId"
          v-model.number="periodYear"
          type="number"
          min="2000"
          max="2100"
          :disabled="disabled"
        />
      </div>
    </div>

    <div
      v-if="selectedFeeType?.billingCycle === 'SEMESTER'"
      class="space-y-1.5"
    >
      <Label :for="semesterSelectId">Semester (Opsional)</Label>
      <Select
        v-model="semesterId"
        :disabled="disabled"
      >
        <SelectTrigger
          :id="semesterSelectId"
          class="w-full"
        >
          <SelectValue placeholder="Pilih semester" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="NONE">Tanpa semester spesifik</SelectItem>
          <SelectItem
            v-for="sem in filteredSemesters"
            :key="sem.id"
            :value="sem.id"
          >
            {{ sem.typeName || `Semester ${sem.sequence}` }}
            {{ sem.isActive ? ' (Aktif)' : '' }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>

    <div class="space-y-1.5">
      <Label :for="amountInputId">Nominal Tagihan</Label>
      <FormattedNumberInput
        :id="amountInputId"
        v-model="amount"
        prefix="Rp "
        thousands
        numeric
        :disabled="disabled"
        data-testid="quick-issue-amount-input"
      />
    </div>
  </template>

  <template v-else>
    <div class="space-y-1.5">
      <Label :for="packageSelectId">Paket Biaya</Label>
      <Select
        v-model="feePackageId"
        :disabled="disabled"
        data-testid="quick-issue-package-select"
      >
        <SelectTrigger
          :id="packageSelectId"
          class="w-full"
        >
          <SelectValue placeholder="Pilih paket biaya" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="pkg in activeFeePackages"
            :key="pkg.id"
            :value="pkg.id"
          >
            {{ pkg.code }} - {{ pkg.name }} ({{
              formatRupiah(
                pkg.items.reduce((sum, item) => sum + item.amount, 0),
              )
            }})
          </SelectItem>
        </SelectContent>
      </Select>
    </div>

    <div
      v-if="selectedFeePackage"
      class="rounded-md border bg-muted/20 p-3 text-control"
    >
      <p class="font-medium text-foreground">
        Komponen Paket ({{ selectedFeePackage.items.length }} item)
      </p>
      <ul class="mt-1.5 space-y-1 text-muted-foreground">
        <li
          v-for="item in selectedFeePackage.items"
          :key="item.id"
          class="flex justify-between gap-2 tabular-nums"
        >
          <span>
            {{
              feeTypes.find((ft) => ft.id === item.feeTypeId)?.name ??
              item.feeTypeId
            }}
          </span>
          <span class="font-medium text-foreground">
            {{ formatRupiah(item.amount) }}
          </span>
        </li>
      </ul>
    </div>
  </template>
</template>
