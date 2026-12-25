<script setup lang="ts">
import { WEEK_DAYS } from '@/features/academic/time-slot'
import { computed, onMounted } from 'vue'
import { AppCombobox, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Empty, EmptyHeader, EmptyTitle } from '@mts241alikhlash/ui/empty'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import ScheduleExportActions from '../components/ScheduleExportActions.vue'
import ScheduleSkeleton from '../components/ScheduleSkeleton.vue'
import ScheduleTable from '../components/ScheduleTable.vue'
import { useSchedule } from '../composables/useSchedule'

const {
  classrooms,
  lessons,
  selectedClassroomId,
  isLoadingSchedule,
  loadError,
  canBrowse,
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

const emptyMessage = computed(() => {
  if (isPersonal.value && lessons.value.length === 0) {
    return 'Jadwal mengajar Anda belum diatur.'
  }
  if (!isPersonal.value && !selectedClassroomId.value) {
    return 'Pilih kelas untuk melihat jadwal pelajaran.'
  }
  return lessons.value.length === 0 ? 'Jadwal kelas ini belum diatur.' : ''
})

function selectClassroom(id: string | null) {
  if (id) void onClassroomChange(id)
}

function retry() {
  if (selectedClassroomId.value) selectClassroom(selectedClassroomId.value)
  else void init()
}

onMounted(() => {
  void init()
})
</script>

<template>
  <PageCard :title="isPersonal ? 'Jadwal Mengajar' : 'Jadwal Pelajaran'">
    <template #actions>
      <ScheduleExportActions
        :sheet="scheduleSheet"
        :disabled="isLoadingSchedule || lessons.length === 0"
      />
    </template>

    <FloatingLabelField
      v-if="canBrowse"
      label="Kelas"
      class="max-w-xs"
      floating
    >
      <AppCombobox
        :model-value="selectedClassroomId"
        :options="scheduleClassroomOptions"
        placeholder="Pilih kelas..."
        search-placeholder="Cari kelas..."
        empty-text="Kelas tidak ditemukan."
        @update:model-value="selectClassroom"
      />
    </FloatingLabelField>

    <ScheduleSkeleton v-if="isLoadingSchedule" />

    <ServiceUnavailable
      v-else-if="loadError"
      subject="Jadwal"
      :message="loadError"
      :retry="retry"
    />

    <Empty v-else-if="emptyMessage">
      <EmptyHeader>
        <EmptyTitle>{{ emptyMessage }}</EmptyTitle>
      </EmptyHeader>
    </Empty>

    <ScheduleTable
      v-else
      :is-personal="isPersonal"
      :user="user"
      :selected-classroom="selectedClassroom"
      :sorted-time-slots="sortedTimeSlots"
      :days="WEEK_DAYS"
      :lesson-map="lessonMap"
    />
  </PageCard>
</template>
