<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { FileText, GraduationCap } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { Separator } from '@mts241alikhlash/ui/separator'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MyStudentDashboard } from '../types'
import StudentAttendanceSummaryCard from './StudentAttendanceSummaryCard.vue'
import StudentLatestScoresCard from './StudentLatestScoresCard.vue'
import TodayLessonsCard from './TodayLessonsCard.vue'

const props = defineProps<{
  data: MyStudentDashboard
  isWeeklyHoliday: boolean
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenOwnReportCard = computed(() => can('report-cards.read-own'))

const classroomLabel = computed(() => {
  const classroom = props.data.classroom
  if (!classroom) return null
  return classroom.name
    ? `${classroom.code} – ${classroom.name}`
    : classroom.code
})
</script>

<template>
  <div class="space-y-4">
    <Card class="shadow-none">
      <CardContent variant="standard">
        <div
          v-if="loading"
          class="space-y-3"
        >
          <Skeleton class="h-4 w-20" />
          <Skeleton class="h-6 w-48" />
        </div>
        <div
          v-else
          class="flex items-center gap-3"
        >
          <div
            class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary/10"
          >
            <GraduationCap class="size-4 text-primary" />
          </div>
          <div class="min-w-0 flex-1">
            <p class="text-xs font-medium text-muted-foreground">Kelas Anda</p>
            <p class="truncate text-base font-semibold">
              {{ classroomLabel ?? 'Belum terdaftar di kelas' }}
            </p>
          </div>
          <Button
            v-if="data.latestReportCard && canOpenOwnReportCard"
            as-child
            variant="outline"
          >
            <RouterLink :to="{ name: 'my-rapor' }">
              <FileText class="size-4" />
              Rapor {{ data.latestReportCard.semesterName }}
            </RouterLink>
          </Button>
        </div>
      </CardContent>
    </Card>

    <Separator />

    <div class="grid gap-4 lg:grid-cols-2">
      <TodayLessonsCard
        :lessons="data.todayLessons"
        :is-weekly-holiday="isWeeklyHoliday"
        :loading="loading"
      />

      <div class="space-y-4">
        <StudentAttendanceSummaryCard
          :attendance="data.attendance"
          :loading="loading"
        />
        <StudentLatestScoresCard
          :scores="data.latestScores"
          :loading="loading"
        />
      </div>
    </div>
  </div>
</template>
