<script setup lang="ts">
import { WEEK_DAYS } from '@/features/academic/time-slot'
import { onMounted } from 'vue'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import ScheduleExportActions from '../components/ScheduleExportActions.vue'
import ScheduleSkeleton from '../components/ScheduleSkeleton.vue'
import ScheduleTable from '../components/ScheduleTable.vue'
import { useSchedule } from '../composables/useSchedule'

const {
  lessons,
  isLoadingSchedule,
  lessonMap,
  sortedTimeSlots,
  scheduleSheet,
  user,
  init,
} = useSchedule()

onMounted(() => {
  void init()
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Jadwal Saya</CardTitle>
        <ScheduleExportActions
          :sheet="scheduleSheet"
          :disabled="isLoadingSchedule || lessons.length === 0"
        />
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <ScheduleSkeleton v-if="isLoadingSchedule" />

        <Empty v-else-if="lessons.length === 0">
          <EmptyHeader>
            <EmptyTitle>Jadwal Anda belum tersedia</EmptyTitle>
            <EmptyDescription>
              Ini terjadi bila Anda belum terdaftar di sebuah kelas pada
              semester berjalan, atau jadwal kelas Anda belum disusun.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>

        <ScheduleTable
          v-else
          is-personal
          :user="user"
          :selected-classroom="undefined"
          :sorted-time-slots="sortedTimeSlots"
          :days="WEEK_DAYS"
          :lesson-map="lessonMap"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
