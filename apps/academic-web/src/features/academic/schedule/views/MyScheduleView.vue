<script setup lang="ts">
import { onMounted } from 'vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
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
  loadError,
  DAYS,
  lessonMap,
  sortedTimeSlots,
  scheduleSheet,
  user,
  showMySchedule,
} = useSchedule()

onMounted(() => {
  void showMySchedule()
})
</script>

<template>
  <PageCard title="Jadwal Saya">
    <template #actions>
      <ScheduleExportActions
        :sheet="scheduleSheet"
        :disabled="isLoadingSchedule || lessons.length === 0"
      />
    </template>

    <ScheduleSkeleton v-if="isLoadingSchedule" />

    <ServiceUnavailable
      v-else-if="loadError"
      subject="Jadwal"
      :message="loadError"
      :retry="() => void showMySchedule()"
    />

    <Empty v-else-if="lessons.length === 0">
      <EmptyHeader>
        <EmptyTitle>Jadwal Anda belum tersedia</EmptyTitle>
        <EmptyDescription>
          Ini terjadi bila Anda belum terdaftar di sebuah kelas pada semester
          berjalan, atau jadwal kelas Anda belum disusun.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <ScheduleTable
      v-else
      is-personal
      :user="user"
      :selected-classroom="undefined"
      :sorted-time-slots="sortedTimeSlots"
      :days="DAYS"
      :lesson-map="lessonMap"
    />
  </PageCard>
</template>
