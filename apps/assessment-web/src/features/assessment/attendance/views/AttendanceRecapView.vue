<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import AttendanceRecapFilters from '../components/AttendanceRecapFilters.vue'
import AttendanceRecapTab from '../components/AttendanceRecapTab.vue'
import { useAttendanceRecap } from '../composables/useAttendanceRecap'

const {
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Rekapitulasi Presensi</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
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

          <Empty v-if="!isFilterReady && !lookupsLoading">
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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
