<script setup lang="ts">
import { useRouter } from 'vue-router'
import { AcademicPeriodSelects } from '@mts241alikhlash/platform/period'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { createLessonColumns } from '../components/lessonColumns'
import { useLessonClassrooms } from '../composables/useLessonClassrooms'

const router = useRouter()
const {
  period,
  classrooms,
  canReadClassrooms,
  isLoading,
  isError,
  isFetching,
  refetch,
} = useLessonClassrooms()

const tableColumns = createLessonColumns({
  onManageSchedule: (cls) => {
    void router.push({
      name: 'classroom-schedule-editor',
      params: { classroomId: cls.id },
      query: { semesterId: period.semesterId.value },
    })
  },
})
</script>

<template>
  <PageCard title="Jadwal Pelajaran">
    <Alert
      v-if="!canReadClassrooms"
      role="status"
    >
      <AlertDescription>
        Daftar kelas tidak dapat dimuat karena akun Anda tidak memiliki izin
        membaca data kelas.
      </AlertDescription>
    </Alert>

    <ServiceUnavailable
      v-else-if="isError"
      subject="Kelas"
      message="Terjadi kesalahan saat mengambil daftar kelas aktif."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="classrooms"
      :is-loading="isLoading"
      item-label="kelas"
      filter-column="code"
      filter-placeholder="Cari kelas..."
    >
      <template #filters>
        <AcademicPeriodSelects
          v-if="period.canRead.value"
          v-model:semester-id="period.selected.value"
          :semesters="period.semesters.value"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada kelas aktif terdaftar." />
      </template>
    </DataTable>
  </PageCard>
</template>
