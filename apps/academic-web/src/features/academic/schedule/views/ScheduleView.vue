<script setup lang="ts">
import { WEEK_DAYS } from '@/features/academic/time-slot'
import { computed, onMounted } from 'vue'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import ScheduleEmptyState from '../components/ScheduleEmptyState.vue'
import ScheduleExportActions from '../components/ScheduleExportActions.vue'
import ScheduleHeader from '../components/ScheduleHeader.vue'
import ScheduleSkeleton from '../components/ScheduleSkeleton.vue'
import ScheduleTable from '../components/ScheduleTable.vue'
import { useSchedule } from '../composables/useSchedule'

const {
  classrooms,
  lessons,
  selectedClassroomId,
  isLoadingSchedule,
  isAdmin,
  isPersonal,
  user,
  selectedClassroom,
  lessonMap,
  sortedTimeSlots,
  scheduleSheet,
  breadcrumbs,
  init,
  onClassroomChange,
} = useSchedule()

useBreadcrumbs(() => breadcrumbs.value)

const scheduleClassroomOptions = computed(() =>
  classrooms.value.map((cls) => ({
    value: cls.id,
    label: formatEntityName(cls.code),
  })),
)

onMounted(() => {
  void init()
})
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-col gap-3 sm:flex-row sm:items-center">
      <ScheduleHeader
        class="flex-1"
        :is-admin="isAdmin"
        :is-personal="isPersonal"
        :selected-classroom-id="selectedClassroomId"
        :options="scheduleClassroomOptions"
        @classroom-change="(id) => void onClassroomChange(id)"
      />

      <ScheduleExportActions
        :sheet="scheduleSheet"
        :disabled="isLoadingSchedule || lessons.length === 0"
      />
    </div>

    <ScheduleSkeleton v-if="isLoadingSchedule" />

    <ScheduleEmptyState
      v-else-if="!isPersonal && !selectedClassroomId"
      message="Pilih kelas untuk melihat jadwal pelajaran."
    />

    <ScheduleEmptyState
      v-else-if="lessons.length === 0"
      :message="`Jadwal ${isPersonal ? 'mengajar Anda' : 'untuk kelas ini'} belum diatur atau kosong.`"
    />

    <ScheduleTable
      v-else
      :is-personal="isPersonal"
      :user="user"
      :selected-classroom="selectedClassroom"
      :sorted-time-slots="sortedTimeSlots"
      :days="WEEK_DAYS"
      :lesson-map="lessonMap"
    />
  </div>
</template>
