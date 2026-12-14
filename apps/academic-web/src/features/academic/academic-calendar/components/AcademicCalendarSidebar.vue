<script setup lang="ts">
import { Calendar as CalendarIcon, ChevronRight, Clock } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useCalendarFormat } from '../composables/useCalendarFormat'
import type { CalendarEventData } from '../types'

defineProps<{
  todayEvents: CalendarEventData[]
  upcomingEvents: CalendarEventData[]
}>()

const emit = defineEmits<{
  'event-click': [event: CalendarEventData]
}>()

const { formatShortDate } = useCalendarFormat()
</script>

<template>
  <div class="space-y-6">
    <Card
      gap="none"
      class="bg-primary/5"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <CardTitle
            size="md"
            class="flex items-center gap-2 text-primary"
          >
            <Clock class="size-4" />
            Kegiatan Hari Ini
          </CardTitle>
        </div>
      </CardHeader>
      <CardContent class="p-3 pt-0">
        <div
          v-if="todayEvents.length > 0"
          class="divide-y divide-border/60 overflow-hidden rounded-xl border bg-background shadow-xs"
        >
          <button
            v-for="event in todayEvents"
            :key="event.id"
            type="button"
            class="group flex w-full cursor-pointer items-center justify-between gap-3 p-3 text-left transition-colors hover:bg-muted/40"
            @click="emit('event-click', event)"
          >
            <span
              class="line-clamp-1 flex-1 text-xs font-medium text-foreground transition-colors group-hover:text-primary sm:text-sm"
            >
              {{ event.title }}
            </span>
            <ChevronRight
              class="size-3.5 shrink-0 text-muted-foreground/40 transition-all group-hover:translate-x-0.5 group-hover:text-primary"
            />
          </button>
        </div>
        <div
          v-else
          class="rounded-xl border border-dashed bg-background/50 py-6 text-center text-sm text-muted-foreground"
        >
          Tidak ada kegiatan hari ini
        </div>
      </CardContent>
    </Card>

    <Card
      gap="none"
      class="bg-muted/30"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <CardTitle
            size="md"
            class="flex items-center gap-2"
          >
            <CalendarIcon class="size-4" />
            Kegiatan Mendatang
          </CardTitle>
        </div>
      </CardHeader>
      <CardContent class="p-3 pt-0">
        <div
          v-if="upcomingEvents.length > 0"
          class="divide-y divide-border/60 overflow-hidden rounded-xl border bg-background shadow-xs"
        >
          <button
            v-for="event in upcomingEvents"
            :key="event.id"
            type="button"
            class="group flex w-full cursor-pointer items-center justify-between gap-3 p-3 text-left transition-colors hover:bg-muted/40"
            @click="emit('event-click', event)"
          >
            <div class="min-w-0 flex-1">
              <div
                class="line-clamp-1 text-xs font-medium text-foreground transition-colors group-hover:text-primary sm:text-sm"
              >
                {{ event.title }}
              </div>
              <div class="mt-0.5 text-xs text-muted-foreground">
                {{ formatShortDate(event.startDate) }}
              </div>
            </div>
            <ChevronRight
              class="size-3.5 shrink-0 text-muted-foreground/40 transition-all group-hover:translate-x-0.5 group-hover:text-primary"
            />
          </button>
        </div>
        <div
          v-else
          class="rounded-xl border border-dashed bg-background/50 py-6 text-center text-sm text-muted-foreground"
        >
          Tidak ada kegiatan mendatang
        </div>
      </CardContent>
    </Card>
  </div>
</template>
