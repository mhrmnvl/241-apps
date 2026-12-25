<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import AttendanceRecapFilters from '../components/AttendanceRecapFilters.vue'
import AttendanceRecapTab from '../components/AttendanceRecapTab.vue'
import { useAttendanceRecap } from '../composables/useAttendanceRecap'

const {
  failure,
  missingPermissions,
  semesters,
  selectedSemesterId,
  selectedGradeId,
  selectedClassroomId,
  selectedMonth,
  selectedYear,
  gradeFilterOptions,
  classroomFilterOptions,
  isFilterReady,
  lookupsLoading,
  recapItems,
  recapLoading,
  trendData,
  classPercentage,
  monthDelta,
} = useAttendanceRecap()
</script>

<template>
  <PageCard title="Rekapitulasi Presensi">
    <Alert
      v-if="missingPermissions.length > 0"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Izin referensi belum lengkap untuk memuat rekapitulasi presensi:
        {{ missingPermissions.join(', ') }}.
      </AlertDescription>
    </Alert>

    <template v-else>
      <AttendanceRecapFilters
        v-model:semester-id="selectedSemesterId"
        v-model:grade-id="selectedGradeId"
        v-model:classroom-id="selectedClassroomId"
        v-model:selected-month="selectedMonth"
        v-model:selected-year="selectedYear"
        :semesters="semesters"
        :grade-filter-options="gradeFilterOptions"
        :classroom-filter-options="classroomFilterOptions"
      />

      <ServiceUnavailable
        v-if="failure.isLoadingError.value"
        subject="Rekap presensi"
        message="Terjadi gangguan saat mengambil rekap presensi."
        :retry="failure.refetch"
        :is-retrying="failure.isFetching.value"
      />

      <Empty v-else-if="!isFilterReady && !lookupsLoading">
        <EmptyHeader>
          <EmptyTitle>Belum ada data</EmptyTitle>
          <EmptyDescription>
            {{
              !selectedSemesterId
                ? semesters.length === 0
                  ? 'Belum ada semester aktif. Aktifkan satu lewat menu Periode Akademik.'
                  : 'Pilih tahun ajaran dan semester terlebih dahulu.'
                : 'Tidak ada kelas untuk filter ini.'
            }}
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <AttendanceRecapTab
        v-else
        :recap-items="recapItems"
        :class-percentage="classPercentage"
        :month-delta="monthDelta"
        :recap-loading="recapLoading"
        :trend-data="trendData"
      />
    </template>
  </PageCard>
</template>
