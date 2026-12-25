<script setup lang="ts">
import { computed, useId } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { createPeriodColumns, type PeriodMonthRow } from './periodColumns'

const props = defineProps<{
  selectedYear: number
  yearOptions: readonly number[]
  monthRows: PeriodMonthRow[]
  isLoading: boolean
  isError: boolean
  canClose: boolean
  canReopen: boolean
}>()

const emit = defineEmits<{
  'update:selectedYear': [value: number]
  close: [row: PeriodMonthRow]
  reopen: [row: PeriodMonthRow]
  retry: []
}>()

const desktopYearFieldId = useId()
const mobileYearFieldId = useId()

const yearSelectValue = computed({
  get: () => String(props.selectedYear),
  set: (value: string) => emit('update:selectedYear', Number(value)),
})

const columns = computed(() =>
  createPeriodColumns({
    canClose: props.canClose,
    canReopen: props.canReopen,
    onClose: (row) => emit('close', row),
    onReopen: (row) => emit('reopen', row),
  }),
)
</script>

<template>
  <div class="space-y-4">
    <ServiceUnavailable
      v-if="isError"
      subject="Periode fiskal"
      message="Status penutupan periode gagal diambil."
      :retry="() => emit('retry')"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="monthRows"
      :is-loading="isLoading"
      hide-pagination
      hide-per-page
      item-label="periode fiskal"
    >
      <template #filters>
        <FloatingLabelField
          label="Tahun"
          :for="desktopYearFieldId"
          class="w-fit min-w-28"
          floating
        >
          <Select v-model="yearSelectValue">
            <SelectTrigger
              :id="desktopYearFieldId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="yearOption in yearOptions"
                :key="yearOption"
                :value="String(yearOption)"
              >
                {{ yearOption }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #mobile-filter>
        <FloatingLabelField
          label="Tahun"
          :for="mobileYearFieldId"
          class="w-fit min-w-28"
          data-testid="periods-mobile-year-filter"
          floating
        >
          <Select v-model="yearSelectValue">
            <SelectTrigger
              :id="mobileYearFieldId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="yearOption in yearOptions"
                :key="yearOption"
                :value="String(yearOption)"
              >
                {{ yearOption }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #empty>
        <DataTableEmpty message="Belum ada data periode fiskal." />
      </template>
    </DataTable>
  </div>
</template>
