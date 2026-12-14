<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { CheckCircle2, ChevronRight, PencilLine } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Progress } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { MyDashboardUngradedAssessment } from '../types'

const props = defineProps<{
  assessments: MyDashboardUngradedAssessment[]
  ungradedTotal: number
}>()

const { can } = useRoleGuard()
const canGrade = computed(() => can('student-scores.read'))

const hiddenUngraded = computed(
  () => props.ungradedTotal - props.assessments.length,
)

function gradedPercent(row: MyDashboardUngradedAssessment): number {
  if (row.studentCount === 0) return 0
  return Math.round((row.gradedCount / row.studentCount) * 100)
}
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <div class="flex w-full items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <PencilLine class="size-4 text-muted-foreground" />
          <CardTitle size="md">Penilaian Belum Selesai</CardTitle>
        </div>
        <RouterLink
          v-if="canGrade && ungradedTotal > 0"
          to="/assessment/items"
          class="flex items-center gap-0.5 text-xs text-muted-foreground hover:text-foreground transition-colors"
        >
          Lihat Semua
          <ChevronRight class="size-3.5" />
        </RouterLink>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <div
        v-if="assessments.length === 0"
        class="flex flex-col items-center gap-2 py-6 text-center text-control text-muted-foreground"
      >
        <CheckCircle2 class="size-8 text-success opacity-70" />
        <p>Semua penilaian sudah lengkap.</p>
      </div>

      <ul
        v-else
        class="space-y-3"
      >
        <li
          v-for="item in assessments"
          :key="item.id"
        >
          <component
            :is="canGrade ? RouterLink : 'div'"
            v-bind="
              canGrade
                ? {
                    to: {
                      name: 'student-score-grading',
                      params: { assessmentItemId: item.id },
                    },
                  }
                : {}
            "
            class="block rounded-lg border px-4 py-3 transition-colors"
            :class="canGrade ? 'hover:bg-muted/50 cursor-pointer' : ''"
          >
            <div class="flex items-center gap-3">
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-medium">{{ item.name }}</p>
                <p class="truncate text-xs text-muted-foreground">
                  {{ item.subjectName }} · {{ item.classroomCode }}
                </p>
              </div>
              <span class="shrink-0 text-xs text-muted-foreground">
                {{ item.gradedCount }}/{{ item.studentCount }}
              </span>
            </div>
            <Progress
              :model-value="gradedPercent(item)"
              class="mt-2 h-1.5"
            />
          </component>
        </li>
      </ul>

      <p
        v-if="hiddenUngraded > 0"
        class="mt-4 border-t pt-3 text-xs text-muted-foreground"
      >
        dan {{ hiddenUngraded }} penilaian lainnya
      </p>
    </CardContent>
  </Card>
</template>
