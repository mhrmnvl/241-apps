<script setup lang="ts">
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { formatWeekday } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import {
  clockLabel,
  prayerTimesOf,
  type PrayerDay,
} from '@/shared/utils/prayerCalendar'

const props = defineProps<{
  label: string
  days: PrayerDay[]
  today: string
  hijriDate: (day: string) => string | null
}>()

const rows = computed(() =>
  props.days.map((day) => {
    const weekday = formatWeekday(day.date)
    return {
      date: day.date,
      weekday,
      number: Number(day.date.slice(8)),
      hijri: props.hijriDate(day.date)?.slice(0, -7) ?? '',
      times: prayerTimesOf(day),
      isFriday: weekday === 'Jumat',
    }
  }),
)
const names = computed(() => rows.value[0]?.times.map(({ name }) => name) ?? [])
</script>

<template>
  <Table
    class="month-table"
    role="table"
    :aria-label="label"
  >
    <TableHeader role="rowgroup">
      <TableRow role="row">
        <TableHead
          scope="col"
          role="columnheader"
          class="month-date-head"
          >Tanggal</TableHead
        >
        <TableHead
          scope="col"
          role="columnheader"
          class="month-date-head"
          >Hijriah</TableHead
        >
        <TableHead
          v-for="name in names"
          :key="name"
          scope="col"
          role="columnheader"
          class="month-time-head"
          >{{ name }}</TableHead
        >
      </TableRow>
    </TableHeader>
    <TableBody role="rowgroup">
      <TableRow
        v-for="row in rows"
        :key="row.date"
        role="row"
        class="month-day"
        :class="{
          'month-day--friday': row.isFriday,
          'month-day--today': row.date === today,
        }"
        :aria-current="row.date === today ? 'date' : undefined"
      >
        <TableHead
          scope="row"
          role="rowheader"
          class="month-date"
        >
          <span class="month-weekday">{{ row.weekday }}</span>
          {{ row.number }}
        </TableHead>
        <TableCell
          role="cell"
          class="month-hijri"
          >{{ row.hijri }}</TableCell
        >
        <TableCell
          v-for="time in row.times"
          :key="time.name"
          role="cell"
          class="month-time"
          >{{ clockLabel(time.minutes) }}</TableCell
        >
      </TableRow>
    </TableBody>
  </Table>
</template>
