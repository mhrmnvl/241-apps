<script setup lang="ts">
import { useId } from 'vue'
import { FileText, RefreshCw } from '@lucide/vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { ActivityReport, DateRangeValue } from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'
import ActivityReportTable from './ActivityReportTable.vue'
import SemesterPresetField from './SemesterPresetField.vue'

defineProps<{
  semesterPresets?: SemesterPresetOption[]
  report: ActivityReport | undefined
  isPending: boolean
  isError: boolean
  onRetry: () => void
}>()

const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
const dateId = useId()
</script>

<template>
  <div class="space-y-4">
    <div class="no-print flex flex-wrap items-end gap-3">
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
      <Skeleton class="h-48 w-full" />
    </div>

    <Alert
      v-else-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat Laporan Aktivitas</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil laporan aktivitas ISAK 35.</span>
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
      v-else-if="!report"
      class="border"
    >
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <FileText aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>Data aktivitas belum tersedia</EmptyTitle>
        <EmptyDescription>
          Pilih rentang tanggal untuk menampilkan laporan aktivitas ISAK 35.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <ActivityReportTable
      v-else
      :report="report"
    />
  </div>
</template>
