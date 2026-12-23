<script setup lang="ts">
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { Button, TooltipButton } from '@mts241alikhlash/ui'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

defineProps<{
  currentMonth: string
  currentYear: string
  months: readonly string[]
  years: string[]
}>()

const emit = defineEmits<{
  prev: []
  next: []
  today: []
  'month-change': [val: string]
  'year-change': [val: string]
}>()
</script>

<template>
  <div
    class="mb-6 flex flex-wrap items-center justify-center gap-3 sm:justify-between sm:gap-4"
  >
    <div class="flex items-center gap-2">
      <TooltipButton
        label="Sebelumnya"
        variant="outline"
        @click="emit('prev')"
      >
        <ChevronLeft class="size-4" />
      </TooltipButton>
      <TooltipButton
        label="Selanjutnya"
        variant="outline"
        @click="emit('next')"
      >
        <ChevronRight class="size-4" />
      </TooltipButton>
      <Button
        type="button"
        variant="outline"
        @click="emit('today')"
      >
        Hari Ini
      </Button>
    </div>

    <div class="flex items-center gap-2">
      <Select
        :model-value="currentMonth"
        @update:model-value="
          (val) => {
            if (typeof val === 'string' && val.length > 0) {
              emit('month-change', val)
            }
          }
        "
      >
        <SelectTrigger class="w-[120px] sm:w-[140px]">
          <SelectValue placeholder="Pilih Bulan" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="(month, idx) in months"
            :key="month"
            :value="String(idx)"
          >
            {{ month }}
          </SelectItem>
        </SelectContent>
      </Select>

      <Select
        :model-value="currentYear"
        @update:model-value="
          (val) => {
            if (typeof val === 'string' && val.length > 0) {
              emit('year-change', val)
            }
          }
        "
      >
        <SelectTrigger class="w-[100px]">
          <SelectValue placeholder="Pilih Tahun" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="year in years"
            :key="year"
            :value="year"
          >
            {{ year }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </div>
</template>
