<script setup lang="ts">
import { computed, useId } from 'vue'
import { BookOpen, RefreshCw } from '@lucide/vue'
import { AppCombobox, DateRangePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type {
  AccountItem,
  DateRangeValue,
  FundItem,
  GeneralLedgerReport,
} from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'
import GeneralLedgerAccountCard from './GeneralLedgerAccountCard.vue'
import SemesterPresetField from './SemesterPresetField.vue'

const props = defineProps<{
  accounts: AccountItem[]
  funds: FundItem[]
  semesterPresets?: SemesterPresetOption[]
  report: GeneralLedgerReport | undefined
  isPending: boolean
  isError: boolean
  onRetry: () => void
}>()

const accountId = defineModel<string>('accountId', { required: true })
const fundId = defineModel<string>('fundId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const accountSelectId = useId()
const fundSelectId = useId()
const dateId = useId()

const accountOptions = computed(() =>
  props.accounts
    .filter((acc) => acc.isPosting)
    .map((acc) => ({
      value: acc.id,
      label: `${acc.code} - ${acc.name}`,
    })),
)
</script>

<template>
  <div class="space-y-4">
    <div class="no-print flex flex-wrap items-end gap-3">
      <FloatingLabelField
        label="Akun COA"
        :for="accountSelectId"
        class="w-full sm:w-64"
        floating
      >
        <AppCombobox
          :id="accountSelectId"
          v-model="accountId"
          :options="accountOptions"
          placeholder="Semua Akun COA"
          search-placeholder="Cari kode atau nama akun..."
          empty-text="Akun COA tidak ditemukan."
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Pos Dana"
        :for="fundSelectId"
        class="w-full sm:w-48"
        floating
      >
        <Select v-model="fundId">
          <SelectTrigger
            :id="fundSelectId"
            class="w-full"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Pos</SelectItem>
            <SelectItem
              v-for="fund in funds"
              :key="fund.id"
              :value="fund.id"
            >
              {{ fund.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <FloatingLabelField
        label="Rentang Tanggal"
        :for="dateId"
        class="w-full sm:w-56"
        floating
      >
        <DateRangePicker
          :id="dateId"
          v-model="dateRange"
        />
      </FloatingLabelField>

      <SemesterPresetField
        v-if="semesterPresets?.length"
        v-model:date-range="dateRange"
        :presets="semesterPresets"
        inline
      />
    </div>

    <div
      v-if="isPending"
      class="space-y-3"
    >
      <Skeleton class="h-10 w-full" />
      <Skeleton class="h-40 w-full" />
    </div>

    <Alert
      v-else-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat Buku Besar</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil data buku besar akun.</span>
        <Button
          type="button"
          variant="outline"
          @click="onRetry"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Empty
      v-else-if="!report || report.accounts.length === 0"
      class="border"
    >
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <BookOpen aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>Belum ada mutasi buku besar</EmptyTitle>
        <EmptyDescription>
          Tidak ada jurnal yang diposting untuk filter akun, pos, dan periode
          yang dipilih.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <div
      v-else
      class="space-y-4"
    >
      <GeneralLedgerAccountCard
        v-for="acc in report.accounts"
        :key="acc.accountId"
        :account="acc"
      />
    </div>
  </div>
</template>
