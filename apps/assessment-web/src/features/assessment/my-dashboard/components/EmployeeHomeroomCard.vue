<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { ChevronRight } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  finalScoreApi,
  finalScoreKeys,
} from '@/features/assessment/final-score'
import { reportCardApi } from '@/features/assessment/report-card/api/reportCardApi'
import { reportCardKeys } from '@/features/assessment/report-card/queryKeys'
import type { SubmissionStatus } from '@/shared/submissionStatus'
import type { MyDashboardSupervisedClassroom } from '../types'

const props = defineProps<{
  classrooms: MyDashboardSupervisedClassroom[]
  semesterId?: string
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenHomeroom = computed(() => can('homeroom-records.read'))
const canReadScores = computed(() => can('student-scores.read'))
const canReadReportCards = computed(() => can('report-cards.read'))

const primary = computed(() =>
  props.classrooms.length === 1 ? props.classrooms[0] : null,
)

const scoresQuery = useQuery({
  queryKey: computed(() =>
    finalScoreKeys.classroom(primary.value?.id ?? '', props.semesterId ?? ''),
  ),
  queryFn: () =>
    finalScoreApi.getClassroom(
      primary.value?.id ?? '',
      props.semesterId || undefined,
    ),
  enabled: computed(() => Boolean(primary.value?.id) && canReadScores.value),
})

const reportCardsQuery = useQuery({
  queryKey: computed(() => [
    ...reportCardKeys.list(primary.value?.id ?? '', props.semesterId ?? ''),
    'summary',
  ]),
  queryFn: () =>
    reportCardApi.getReportCards({
      classroomId: primary.value?.id,
      semesterId: props.semesterId || undefined,
      page: 1,
      limit: 1,
    }),
  enabled: computed(
    () => Boolean(primary.value?.id) && canReadReportCards.value,
  ),
})

const subjectStats = computed(() => {
  const subjects = scoresQuery.data.value?.subjects
  if (!subjects) return null
  const count = (status: SubmissionStatus) =>
    subjects.filter((subject) => subject.submissionStatus === status).length
  return {
    total: subjects.length,
    sent: count('SUBMITTED'),
    unsentChanges: count('OUTDATED'),
  }
})

const isLocked = computed(() => scoresQuery.data.value?.isLocked ?? null)
const publishedCount = computed(
  () => reportCardsQuery.data.value?.meta.summary.published ?? null,
)

const detailsLoading = computed(
  () =>
    Boolean(props.loading) ||
    (Boolean(primary.value) &&
      ((canReadScores.value && scoresQuery.isPending.value) ||
        (canReadReportCards.value && reportCardsQuery.isPending.value))),
)
</script>

<template>
  <Card
    gap="none"
    class="h-full"
  >
    <CardHeader standard>
      <CardTitle size="md">Wali Kelas</CardTitle>
      <Button
        v-if="canOpenHomeroom"
        as-child
        variant="ghost"
        size="sm"
      >
        <RouterLink :to="{ name: 'homeroom-score-status' }">
          Status Nilai
          <ChevronRight />
        </RouterLink>
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <div
        v-if="detailsLoading"
        class="grid grid-cols-2 gap-4"
      >
        <Skeleton
          v-for="i in 6"
          :key="i"
          class="h-10 w-full rounded-md"
        />
      </div>

      <dl
        v-else-if="primary"
        class="grid grid-cols-2 gap-4"
      >
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Kelas</dt>
          <dd class="mt-0.5 font-medium">{{ primary.code }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Jumlah Siswa
          </dt>
          <dd class="mt-0.5 tabular-nums">{{ primary.studentCount }} siswa</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Nilai Mapel Masuk
          </dt>
          <dd class="mt-0.5 tabular-nums">
            {{
              subjectStats
                ? `${subjectStats.sent} / ${subjectStats.total}`
                : '-'
            }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Perlu Kirim Ulang
          </dt>
          <dd
            class="mt-0.5 tabular-nums"
            :class="
              subjectStats?.unsentChanges ? 'text-warning font-medium' : ''
            "
          >
            {{
              subjectStats
                ? subjectStats.unsentChanges > 0
                  ? `${subjectStats.unsentChanges} mapel`
                  : '0'
                : '-'
            }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Status Nilai
          </dt>
          <dd
            class="mt-0.5"
            :class="
              isLocked === true
                ? 'text-success font-medium'
                : 'text-muted-foreground'
            "
          >
            {{ isLocked === null ? '-' : isLocked ? 'Terkunci' : 'Terbuka' }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Rapor Terbit
          </dt>
          <dd class="mt-0.5 tabular-nums">
            {{
              publishedCount === null
                ? '-'
                : `${publishedCount} / ${primary.studentCount}`
            }}
          </dd>
        </div>
      </dl>

      <ul
        v-else
        class="divide-y divide-border"
      >
        <li
          v-for="cls in classrooms"
          :key="cls.id"
          class="flex items-center justify-between gap-3 py-2 first:pt-0 last:pb-0 text-control"
        >
          <span class="font-medium">{{ cls.code }}</span>
          <span class="tabular-nums text-muted-foreground">
            {{ cls.studentCount }} siswa
          </span>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
