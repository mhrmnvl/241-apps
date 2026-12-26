<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { ref, useId } from 'vue'
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import {
  Button,
  PageCard,
  ServiceUnavailable,
  TooltipButton,
} from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import AttendanceDetailDialog from '../components/AttendanceDetailDialog.vue'
import MyAttendanceCalendarGrid from '../components/MyAttendanceCalendarGrid.vue'
import { useMyAttendance } from '../composables/useMyAttendance'
import { type CalendarDayCell } from '../logic/myAttendanceCalendar'
import type { Attendance } from '../types'

const filterId = useId()
const isDetailOpen = ref(false)
const selectedDayAttendances = ref<Attendance[]>([])
const selectedDate = ref<Date | null>(null)

const currentYearNum = currentYearWib()
const years = Array.from({ length: 7 }, (_, i) =>
  String(currentYearNum - 3 + i),
)

const {
  loadError,
  isFetching,
  reload,
  selectedMonth,
  selectedYear,
  statItems,
  calendarDays,
  prevMonth,
  nextMonth,
  setToday,
} = useMyAttendance()

function handleDayClick(day: CalendarDayCell) {
  if (day.attendances.length === 0) return
  selectedDayAttendances.value = day.attendances
  selectedDate.value = day.date
  isDetailOpen.value = true
}
</script>

<template>
  <PageCard title="Presensi Saya">
    <ServiceUnavailable
      v-if="loadError"
      subject="Presensi Anda"
      :message="loadError"
      :retry="reload"
      :is-retrying="isFetching"
    />
    <template v-else>
      <dl
        class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
      >
        <div
          v-for="item in statItems"
          :key="item.label"
          class="flex flex-col gap-0.5"
        >
          <dt class="text-control text-muted-foreground">{{ item.label }}</dt>
          <dd
            class="font-medium"
            :class="item.color"
          >
            {{ item.value }}
          </dd>
        </div>
      </dl>

      <div class="flex flex-wrap items-end justify-between gap-3">
        <div class="flex items-center gap-2">
          <TooltipButton
            label="Bulan Sebelumnya"
            variant="outline"
            @click="prevMonth"
          >
            <ChevronLeft class="size-4" />
          </TooltipButton>
          <Button
            variant="outline"
            @click="setToday"
          >
            Bulan Ini
          </Button>
          <TooltipButton
            label="Bulan Selanjutnya"
            variant="outline"
            @click="nextMonth"
          >
            <ChevronRight class="size-4" />
          </TooltipButton>
        </div>

        <div class="flex items-end gap-2">
          <FloatingLabelField
            label="Bulan"
            :for="`${filterId}-month`"
            class="w-fit min-w-36"
            floating
          >
            <Select
              :model-value="selectedMonth.toString()"
              @update:model-value="(val) => (selectedMonth = Number(val))"
            >
              <SelectTrigger
                :id="`${filterId}-month`"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="(month, idx) in MONTH_NAMES"
                  :key="month"
                  :value="idx.toString()"
                >
                  {{ month }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>

          <FloatingLabelField
            label="Tahun"
            :for="`${filterId}-year`"
            class="w-fit min-w-28"
            floating
          >
            <Select
              :model-value="selectedYear.toString()"
              @update:model-value="(val) => (selectedYear = Number(val))"
            >
              <SelectTrigger
                :id="`${filterId}-year`"
                class="w-full"
              >
                <SelectValue />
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
          </FloatingLabelField>
        </div>
      </div>

      <MyAttendanceCalendarGrid
        :days="calendarDays"
        @select="handleDayClick"
      />
    </template>

    <template #dialogs>
      <AttendanceDetailDialog
        v-model:open="isDetailOpen"
        :date="selectedDate"
        :attendances="selectedDayAttendances"
      />
    </template>
  </PageCard>
</template>
