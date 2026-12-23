<script setup lang="ts">
import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  ATTENDANCE_BADGE_VARIANT,
  ATTENDANCE_STATUS_LABEL,
} from '../constants/attendanceStatus'
import type { CalendarDayCell } from '../logic/myAttendanceCalendar'

const MONDAY_FIRST = [...WEEKDAY_NAMES.slice(1), WEEKDAY_NAMES[0]]

defineProps<{
  days: CalendarDayCell[]
}>()

const emit = defineEmits<{ select: [day: CalendarDayCell] }>()
</script>

<template>
  <div class="overflow-hidden rounded-md border bg-card">
    <div
      class="grid grid-cols-7 border-b bg-table-header text-center text-control font-medium"
    >
      <div
        v-for="(day, idx) in MONDAY_FIRST"
        :key="day"
        class="border-r py-2 last:border-r-0"
        :class="idx === 6 ? 'text-destructive' : 'text-muted-foreground'"
      >
        {{ day }}
      </div>
    </div>

    <div class="grid auto-rows-fr grid-cols-7">
      <div
        v-for="(day, idx) in days"
        :key="`${day.dateStr}-${idx}`"
        :data-date="day.dateStr"
        class="relative flex min-h-24 flex-col justify-between border-r border-b p-1.5 transition-colors sm:p-2"
        :class="[
          (idx + 1) % 7 === 0 ? 'border-r-0' : '',
          !day.isCurrentMonth
            ? 'bg-muted/20 text-muted-foreground/40'
            : day.isSunday
              ? 'bg-destructive/5'
              : 'bg-card hover:bg-muted/20',
          day.attendances.length > 0 ? 'cursor-pointer' : '',
        ]"
        @click="emit('select', day)"
      >
        <div class="flex items-center justify-between">
          <span
            class="inline-flex size-6 items-center justify-center rounded-full text-control font-medium"
            :class="[
              day.isToday
                ? 'bg-primary font-semibold text-primary-foreground'
                : day.isSunday && day.isCurrentMonth
                  ? 'text-destructive'
                  : !day.isCurrentMonth
                    ? 'text-muted-foreground/40'
                    : 'text-foreground',
            ]"
          >
            {{ day.dayNumber }}
          </span>

          <span
            v-if="day.attendances.length > 1"
            class="text-xs text-muted-foreground"
          >
            {{ day.attendances.length }} sesi
          </span>
        </div>

        <div class="mt-1 flex flex-1 flex-col justify-end space-y-1">
          <template
            v-for="(att, aIdx) in day.attendances.slice(0, 2)"
            :key="att.id ?? aIdx"
          >
            <div class="flex justify-center">
              <Badge
                :variant="ATTENDANCE_BADGE_VARIANT[att.status] ?? 'outline'"
              >
                {{ ATTENDANCE_STATUS_LABEL[att.status] ?? att.status }}
              </Badge>
            </div>
            <p
              v-if="att.note"
              class="truncate px-0.5 text-center text-xs leading-tight text-muted-foreground"
              :title="att.note"
            >
              {{ att.note }}
            </p>
          </template>

          <p
            v-if="day.attendances.length > 2"
            class="text-center text-xs font-medium text-muted-foreground"
          >
            +{{ day.attendances.length - 2 }} lainnya
          </p>
        </div>
      </div>
    </div>
  </div>
</template>
