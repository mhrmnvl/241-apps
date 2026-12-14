<script setup lang="ts">
import { BookOpen, PencilLine, School, Users } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MyEmployeeDashboard } from '../types'
import EmployeeLessonsCard from './EmployeeLessonsCard.vue'
import EmployeeUngradedCard from './EmployeeUngradedCard.vue'

defineProps<{
  data: MyEmployeeDashboard
  isWeeklyHoliday: boolean
  loading?: boolean
  todayDate?: string
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <Card class="shadow-none">
        <CardContent variant="standard">
          <div
            v-if="loading"
            class="space-y-3"
          >
            <Skeleton class="h-4 w-20" />
            <Skeleton class="h-8 w-16" />
          </div>
          <div
            v-else
            class="flex items-start justify-between"
          >
            <div>
              <p class="text-xs font-medium text-muted-foreground">
                Kelas Diampu
              </p>
              <p class="mt-1 text-2xl font-semibold">
                {{ data.load.classroomCount }}
              </p>
              <p class="mt-0.5 text-xs text-muted-foreground">
                Kelas aktif semester ini
              </p>
            </div>
            <div
              class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-info/10"
            >
              <School class="size-4 text-info" />
            </div>
          </div>
        </CardContent>
      </Card>

      <Card class="shadow-none">
        <CardContent variant="standard">
          <div
            v-if="loading"
            class="space-y-3"
          >
            <Skeleton class="h-4 w-20" />
            <Skeleton class="h-8 w-16" />
          </div>
          <div
            v-else
            class="flex items-start justify-between"
          >
            <div>
              <p class="text-xs font-medium text-muted-foreground">
                Mata Pelajaran
              </p>
              <p class="mt-1 text-2xl font-semibold">
                {{ data.load.subjectCount }}
              </p>
              <p class="mt-0.5 text-xs text-muted-foreground">
                Mapel diampu semester ini
              </p>
            </div>
            <div
              class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary/10"
            >
              <BookOpen class="size-4 text-primary" />
            </div>
          </div>
        </CardContent>
      </Card>

      <Card class="shadow-none">
        <CardContent variant="standard">
          <div
            v-if="loading"
            class="space-y-3"
          >
            <Skeleton class="h-4 w-20" />
            <Skeleton class="h-8 w-16" />
          </div>
          <div
            v-else
            class="flex items-start justify-between"
          >
            <div>
              <p class="text-xs font-medium text-muted-foreground">
                Belum Dinilai
              </p>
              <p class="mt-1 text-2xl font-semibold">
                {{ data.ungradedTotal }}
              </p>
              <p class="mt-0.5 text-xs text-muted-foreground">
                Penilaian perlu diselesaikan
              </p>
            </div>
            <div
              class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-warning/10"
            >
              <PencilLine class="size-4 text-warning" />
            </div>
          </div>
        </CardContent>
      </Card>
    </div>

    <EmployeeLessonsCard
      :lessons="data.todayLessons"
      :is-weekly-holiday="isWeeklyHoliday"
      :loading="loading"
      :today-date="todayDate"
    />

    <div class="grid gap-4 lg:grid-cols-2">
      <Card
        v-if="data.supervisedClassrooms.length > 0"
        gap="none"
        class="shadow-none"
      >
        <CardHeader standard>
          <div class="flex items-center gap-2">
            <Users class="size-4 text-muted-foreground" />
            <CardTitle size="md">Perwalian Kelas</CardTitle>
          </div>
        </CardHeader>
        <CardContent variant="standard">
          <ul class="space-y-2">
            <li
              v-for="classroom in data.supervisedClassrooms"
              :key="classroom.id"
              class="flex items-center justify-between rounded-lg border px-4 py-2"
            >
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-medium">{{ classroom.code }}</p>
                <p
                  v-if="classroom.name && classroom.name !== classroom.code"
                  class="truncate text-xs text-muted-foreground"
                >
                  {{ classroom.name }}
                </p>
              </div>
              <Badge
                variant="secondary"
                class="shrink-0"
              >
                {{ classroom.studentCount }} siswa
              </Badge>
            </li>
          </ul>
        </CardContent>
      </Card>

      <EmployeeUngradedCard
        :assessments="data.ungradedAssessments"
        :ungraded-total="data.ungradedTotal"
      />
    </div>
  </div>
</template>
