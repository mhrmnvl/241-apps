<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { ChevronRight, ClipboardList } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MyDashboardScore } from '../types'

defineProps<{
  scores: MyDashboardScore[]
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenOwnScores = computed(() => can('student-scores.read-own'))
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <div class="flex w-full items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <ClipboardList class="size-4 text-muted-foreground" />
          <CardTitle size="md">Nilai Terbaru</CardTitle>
        </div>
        <RouterLink
          v-if="canOpenOwnScores"
          :to="{ name: 'my-scores' }"
          class="flex items-center gap-0.5 text-xs text-muted-foreground hover:text-foreground transition-colors"
        >
          Lihat Semua
          <ChevronRight class="size-3.5" />
        </RouterLink>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <div
        v-if="loading"
        class="space-y-2"
      >
        <Skeleton
          v-for="i in 3"
          :key="i"
          class="h-[var(--control-h-lg,2.25rem)] w-full rounded-lg"
        />
      </div>
      <p
        v-else-if="scores.length === 0"
        class="py-6 text-center text-control text-muted-foreground"
      >
        Belum ada nilai yang masuk.
      </p>
      <ul
        v-else
        class="space-y-2"
      >
        <li
          v-for="score in scores"
          :key="score.id"
          class="flex items-center gap-3 rounded-lg border px-4 py-2"
        >
          <div class="min-w-0 flex-1">
            <p class="truncate text-sm font-medium">{{ score.subjectName }}</p>
            <p class="truncate text-xs text-muted-foreground">
              {{ score.assessmentName }}
            </p>
          </div>
          <Badge
            variant="secondary"
            class="shrink-0"
          >
            {{ score.score ?? '-' }} / {{ score.maxScore }}
          </Badge>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
