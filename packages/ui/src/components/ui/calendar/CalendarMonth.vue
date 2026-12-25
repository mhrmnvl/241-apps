<script setup lang="ts">
import type { DateValue } from 'reka-ui'
import type { Grid } from 'reka-ui/date'
import {
  CalendarCell,
  CalendarCellTrigger,
  CalendarGrid,
  CalendarGridBody,
  CalendarGridHead,
  CalendarGridRow,
  CalendarHeadCell,
} from '.'

defineProps<{ month: Grid<DateValue>; weekDays: string[] }>()
</script>

<template>
  <CalendarGrid>
    <CalendarGridHead>
      <CalendarGridRow>
        <CalendarHeadCell
          v-for="(day, index) in weekDays"
          :key="index"
          class="font-medium text-foreground"
        >
          {{ day }}
        </CalendarHeadCell>
      </CalendarGridRow>
    </CalendarGridHead>
    <CalendarGridBody>
      <CalendarGridRow
        v-for="(weekDates, index) in month.rows"
        :key="index"
        class="mt-1 w-full"
      >
        <CalendarCell
          v-for="weekDate in weekDates"
          :key="weekDate.toString()"
          :date="weekDate"
        >
          <CalendarCellTrigger
            :day="weekDate"
            :month="month.value"
          />
        </CalendarCell>
      </CalendarGridRow>
    </CalendarGridBody>
  </CalendarGrid>
</template>
