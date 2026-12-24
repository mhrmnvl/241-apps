<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, useId } from 'vue'
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { PayrollRunIntegrationItem } from '../../shared/types'
import PayrollQueueTable from './PayrollQueueTable.vue'

const props = defineProps<{
  runs: PayrollRunIntegrationItem[]
  isPending: boolean
  isError: boolean
  canPost: boolean
}>()

const yearFilter = defineModel<string>('yearFilter', { required: true })

const emit = defineEmits<{
  refresh: []
  openPost: [run: PayrollRunIntegrationItem]
}>()

const yearSelectId = useId()

const yearOptions = computed(() => {
  const currentYear = currentYearWib()
  const years = new Set<number>([currentYear, currentYear - 1, currentYear + 1])
  for (const run of props.runs) {
    years.add(run.year)
  }
  return Array.from(years)
    .sort((a, b) => b - a)
    .map(String)
})
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <FloatingLabelField
        label="Tahun Daftar Gaji"
        :for="yearSelectId"
        class="w-fit min-w-40"
        floating
      >
        <Select
          v-model="yearFilter"
          data-testid="payroll-year-filter"
        >
          <SelectTrigger :id="yearSelectId">
            <SelectValue placeholder="Semua Tahun" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Tahun</SelectItem>
            <SelectItem
              v-for="yr in yearOptions"
              :key="yr"
              :value="yr"
            >
              {{ yr }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <Button
        type="button"
        variant="outline"
        :disabled="isPending"
        @click="emit('refresh')"
      >
        <RefreshCw aria-hidden="true" />
        Muat Ulang Gaji
      </Button>
    </div>

    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat antrean daftar gaji</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Data daftar gaji disetujui dari layanan SDM gagal diambil.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('refresh')"
        >
          Coba Lagi
        </Button>
      </AlertDescription>
    </Alert>

    <PayrollQueueTable
      v-else
      :runs="runs"
      :is-pending="isPending"
      :can-post="canPost"
      @open-post="(run) => emit('openPost', run)"
    />
  </div>
</template>
