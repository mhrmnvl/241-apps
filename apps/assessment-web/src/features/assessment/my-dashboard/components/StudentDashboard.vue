<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { reportCardApi } from '@/features/assessment/report-card/api/reportCardApi'
import { reportCardKeys } from '@/features/assessment/report-card/queryKeys'
import { studentScoreApi } from '@/features/assessment/student-score/api/studentScoreApi'
import { studentScoreQueryKeys } from '@/features/assessment/student-score/queryKeys'
import { buildStudentKpis } from '../logic/studentDashboardKpis'
import type { MyStudentDashboard } from '../types'
import StudentLatestReportCard from './StudentLatestReportCard.vue'
import StudentLatestScoresCard from './StudentLatestScoresCard.vue'

const props = defineProps<{
  data: MyStudentDashboard
  semesterId?: string
  isWeeklyHoliday?: boolean
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canReadScores = computed(() => can('student-scores.read-own'))
const canReadReportCards = computed(() => can('report-cards.read-own'))

const scoresQuery = useQuery({
  queryKey: studentScoreQueryKeys.my(),
  queryFn: () => studentScoreApi.listMyScores(),
  enabled: canReadScores,
})

const reportCardsQuery = useQuery({
  queryKey: reportCardKeys.mine(),
  queryFn: () => reportCardApi.listAllMine(),
  enabled: canReadReportCards,
})

const learningQuery = useQuery({
  queryKey: reportCardKeys.myLearningSummary(),
  queryFn: () => reportCardApi.getMyLearningSummary(),
  enabled: canReadScores,
})

const classroomLabel = computed(() => {
  const classroom = props.data.classroom
  if (!classroom) return '-'
  return classroom.name && classroom.name !== classroom.code
    ? `${classroom.code} – ${classroom.name}`
    : (classroom.code ?? '-')
})

const subjectCount = computed(() => {
  const raw = scoresQuery.data.value ?? []
  const filtered = props.semesterId
    ? raw.filter(
        (item) =>
          (item.assessmentItem?.teachingAssignment?.semesterId ??
            item.enrollment?.semesterId) === props.semesterId,
      )
    : raw
  const ids = new Set<string>()
  for (const item of filtered) {
    const ta = item.assessmentItem?.teachingAssignment
    const key = ta?.id ?? ta?.subject?.name
    if (key) ids.add(key)
  }
  return ids.size
})

const latestReportCard = computed(
  () => reportCardsQuery.data.value?.data?.[0] ?? null,
)

const scoresLoading = computed(
  () =>
    Boolean(props.loading) ||
    (canReadScores.value && scoresQuery.isPending.value),
)
const reportCardsLoading = computed(
  () =>
    Boolean(props.loading) ||
    (canReadReportCards.value && reportCardsQuery.isPending.value),
)
const learningLoading = computed(
  () =>
    Boolean(props.loading) ||
    (canReadScores.value && learningQuery.isPending.value),
)

const kpis = computed(() =>
  buildStudentKpis({
    classroomLabel: classroomLabel.value,
    subjectCount: subjectCount.value,
    latestReportCard: latestReportCard.value,
    learning: learningQuery.data.value ?? null,
    baseLoading: Boolean(props.loading),
    scoresLoading: scoresLoading.value,
    reportCardsLoading: reportCardsLoading.value,
    learningLoading: learningLoading.value,
    canReadScores: canReadScores.value,
    canReadReportCards: canReadReportCards.value,
  }),
)
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      <component
        :is="kpi.routeName ? RouterLink : 'div'"
        v-for="kpi in kpis"
        :key="kpi.key"
        v-bind="kpi.routeName ? { to: { name: kpi.routeName } } : {}"
        class="block"
      >
        <Card
          gap="none"
          class="h-full transition-colors"
          :class="kpi.routeName && 'hover:border-primary/40'"
        >
          <CardContent variant="standard">
            <div
              v-if="kpi.loading"
              class="space-y-1.5"
            >
              <Skeleton class="h-3.5 w-20" />
              <Skeleton class="h-6 w-16" />
            </div>
            <div
              v-else
              class="flex items-center justify-between gap-2"
            >
              <div class="min-w-0">
                <p class="text-[var(--text-label)] text-muted-foreground">
                  {{ kpi.label }}
                </p>
                <p class="mt-0.5 truncate text-base font-semibold tabular-nums">
                  {{ kpi.value }}
                </p>
              </div>
              <div
                class="flex size-8 shrink-0 items-center justify-center rounded-lg"
                :class="kpi.iconClass"
              >
                <component
                  :is="kpi.icon"
                  class="size-4"
                />
              </div>
            </div>
          </CardContent>
        </Card>
      </component>
    </div>

    <div class="grid gap-4 lg:grid-cols-3 lg:items-stretch">
      <StudentLatestScoresCard
        class="lg:col-span-2"
        :scores="data.latestScores"
        :loading="loading"
      />
      <StudentLatestReportCard
        class="lg:col-span-1"
        :report-card="latestReportCard"
        :loading="reportCardsLoading"
      />
    </div>
  </div>
</template>
