<script setup lang="ts">
import { computed } from 'vue'
import { ChevronRight } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useCalendarFormat } from '../composables/useCalendarFormat'
import type { CalendarEventData } from '../types'

const props = defineProps<{
  todayEvents: CalendarEventData[]
  upcomingEvents: CalendarEventData[]
}>()

const emit = defineEmits<{
  'event-click': [event: CalendarEventData]
}>()

const { formatShortDate } = useCalendarFormat()

const sections = computed(() => [
  {
    title: 'Kegiatan Hari Ini',
    events: props.todayEvents,
    emptyText: 'Tidak ada kegiatan hari ini.',
    showsDate: false,
  },
  {
    title: 'Kegiatan Mendatang',
    events: props.upcomingEvents,
    emptyText: 'Tidak ada kegiatan mendatang.',
    showsDate: true,
  },
])
</script>

<template>
  <div class="space-y-4">
    <Card
      v-for="section in sections"
      :key="section.title"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">{{ section.title }}</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <div
          v-if="section.events.length > 0"
          class="divide-y"
        >
          <button
            v-for="event in section.events"
            :key="event.id"
            type="button"
            class="group flex w-full cursor-pointer items-center justify-between gap-3 py-2 text-left"
            @click="emit('event-click', event)"
          >
            <span class="min-w-0 flex-1">
              <span
                class="line-clamp-1 font-medium transition-colors group-hover:text-primary"
              >
                {{ event.title }}
              </span>
              <span
                v-if="section.showsDate"
                class="text-xs text-muted-foreground"
              >
                {{ formatShortDate(event.startDate) }}
              </span>
            </span>
            <ChevronRight class="size-4 shrink-0 text-muted-foreground" />
          </button>
        </div>
        <p
          v-else
          class="py-8 text-center text-muted-foreground"
        >
          {{ section.emptyText }}
        </p>
      </CardContent>
    </Card>
  </div>
</template>
