<script setup lang="ts">
import { computed } from 'vue'
import { CalendarOff, Clock, DoorClosed } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MyDashboardLesson } from '../types'

const props = defineProps<{
  lessons: MyDashboardLesson[]
  isWeeklyHoliday: boolean
  loading?: boolean
}>()

const isEmpty = computed(() => props.lessons.length === 0)
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <div class="flex items-center gap-2">
        <Clock class="size-4 text-muted-foreground" />
        <CardTitle size="md">Jadwal Hari Ini</CardTitle>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <div
        v-if="loading"
        class="space-y-2"
      >
        <Skeleton
          v-for="i in 4"
          :key="i"
          class="h-[var(--control-h-lg,2.25rem)] w-full rounded-lg"
        />
      </div>

      <div
        v-else-if="isEmpty"
        class="flex flex-col items-center gap-2 py-6 text-center text-control text-muted-foreground"
      >
        <CalendarOff class="size-8 opacity-40" />
        <p v-if="isWeeklyHoliday">Hari ini libur mingguan.</p>
        <p v-else>Tidak ada jadwal hari ini.</p>
      </div>

      <ul
        v-else
        class="space-y-2"
      >
        <li
          v-for="lesson in lessons"
          :key="lesson.id"
          class="flex items-center gap-3 rounded-lg border px-4 py-2"
        >
          <div class="w-24 shrink-0 text-sm font-medium text-muted-foreground">
            {{ lesson.startTime }} - {{ lesson.endTime }}
          </div>
          <div class="min-w-0 flex-1">
            <p class="truncate text-sm font-medium">{{ lesson.subjectName }}</p>
            <p class="truncate text-xs text-muted-foreground">
              {{ lesson.employeeName ?? lesson.classroomCode ?? '-' }}
            </p>
          </div>
          <Badge
            v-if="lesson.room"
            variant="secondary"
            class="shrink-0"
          >
            <DoorClosed class="size-3" />
            {{ lesson.room }}
          </Badge>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
