<script setup lang="ts">
import { BookOpen, CalendarDays } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useAcademicInfo } from '../composables/useAcademicInfo'

const {
  todayLabel,
  todayLessons,
  upcomingEvents,
  isLoadingSchedule,
  isLoadingEvents,
  scheduleError,
  eventsError,
  refetchSchedule,
  refetchEvents,
} = useAcademicInfo()
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BookOpen class="size-5 text-primary" />
          <div>
            <CardTitle size="md">Jadwal Hari Ini</CardTitle>
            <p class="mt-0.5 text-sm text-muted-foreground">{{ todayLabel }}</p>
          </div>
        </div>
      </CardHeader>
      <CardContent variant="standard">
        <div
          v-if="isLoadingSchedule"
          class="space-y-3"
        >
          <Skeleton
            v-for="i in 4"
            :key="i"
            class="h-14 w-full rounded-xl"
          />
        </div>
        <Alert
          v-else-if="scheduleError"
          variant="destructive"
          role="alert"
        >
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>{{ scheduleError }}</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void refetchSchedule()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>
        <div
          v-else-if="todayLessons.length === 0"
          class="rounded-xl border border-dashed py-10 text-center text-sm text-muted-foreground"
        >
          Tidak ada pelajaran hari ini.
        </div>
        <div
          v-else
          class="space-y-3"
        >
          <div
            v-for="row in todayLessons"
            :key="row.id"
            class="flex items-center gap-4 rounded-xl border bg-muted/30 px-4 py-3"
          >
            <div
              class="flex min-w-[56px] flex-col items-center justify-center text-center"
            >
              <span class="text-xs font-semibold text-primary">
                {{ row.startTime }}
              </span>
              <span class="text-xs text-muted-foreground">
                {{ row.endTime }}
              </span>
            </div>
            <div class="h-8 w-px bg-border" />
            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-semibold">
                {{ row.subjectName }}
              </p>
              <p class="truncate text-xs text-muted-foreground">
                {{ row.subtitle }}
              </p>
            </div>
          </div>
        </div>
      </CardContent>
    </Card>

    <div class="grid gap-6">
      <Card
        gap="none"
        class="overflow-hidden"
      >
        <CardHeader standard>
          <div class="flex items-center gap-3">
            <CalendarDays class="size-5 text-primary" />
            <CardTitle size="md">Kegiatan Mendatang</CardTitle>
          </div>
        </CardHeader>
        <CardContent variant="standard">
          <div
            v-if="isLoadingEvents"
            class="space-y-3"
          >
            <Skeleton
              v-for="i in 3"
              :key="i"
              class="h-14 w-full rounded-xl"
            />
          </div>
          <Alert
            v-else-if="eventsError"
            variant="destructive"
            role="alert"
          >
            <AlertDescription class="flex items-center justify-between gap-2">
              <span>{{ eventsError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void refetchEvents()"
              >
                Muat Ulang
              </Button>
            </AlertDescription>
          </Alert>
          <div
            v-else-if="upcomingEvents.length === 0"
            class="rounded-xl border border-dashed py-10 text-center text-sm text-muted-foreground"
          >
            Tidak ada kegiatan mendatang.
          </div>
          <div
            v-else
            class="space-y-3"
          >
            <div
              v-for="event in upcomingEvents"
              :key="event.id"
              class="rounded-xl border bg-muted/30 px-4 py-3"
            >
              <div class="flex items-start justify-between gap-2">
                <p class="line-clamp-1 text-sm font-semibold">
                  {{ event.title }}
                </p>
                <Badge
                  variant="secondary"
                  class="shrink-0"
                >
                  {{ event.dateLabel }}
                </Badge>
              </div>
              <p
                v-if="event.description"
                class="mt-1 line-clamp-2 text-xs text-muted-foreground"
              >
                {{ event.description }}
              </p>
              <div
                v-if="event.endDate !== event.startDate || event.startTime"
                class="mt-1.5 flex items-center gap-1 text-xs text-muted-foreground"
              >
                <CalendarDays class="size-3" />
                <span v-if="event.endDate !== event.startDate">
                  {{ event.dateLabel }} – {{ event.endDateLabel }}
                </span>
                <span v-if="event.startTime && event.endTime">
                  {{ event.startTime }} – {{ event.endTime }}
                </span>
                <span v-else-if="event.startTime">
                  {{ event.startTime }}
                </span>
              </div>
            </div>
          </div>
        </CardContent>
      </Card>
    </div>
  </div>
</template>
