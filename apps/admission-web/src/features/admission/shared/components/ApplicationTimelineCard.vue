<script setup lang="ts">
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import {
  AlertTriangle,
  CheckCircle2,
  Circle,
  Clock,
  XCircle,
} from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { computed } from 'vue'
import { buildTimelineEvents } from '../timeline'
import type { TimelineApplication, TimelineState } from '../timeline'

const props = defineProps<{
  application: TimelineApplication
  title?: string
}>()

const events = computed(() => buildTimelineEvents(props.application))

function iconFor(state: TimelineState) {
  if (state === 'done') return CheckCircle2
  if (state === 'current') return Clock
  if (state === 'warning') return AlertTriangle
  if (state === 'rejected') return XCircle
  return Circle
}

function colorClass(state: TimelineState): string {
  if (state === 'done') return 'text-primary'
  if (state === 'current') return 'text-foreground'
  if (state === 'warning' || state === 'rejected') return 'text-destructive'
  return 'text-muted-foreground'
}
</script>

<template>
  <Card>
    <CardHeader>
      <CardTitle>{{ title ?? 'Riwayat Pendaftaran' }}</CardTitle>
    </CardHeader>
    <CardContent>
      <ol class="space-y-4">
        <li
          v-for="event in events"
          :key="event.key"
          data-test="timeline-event"
          class="flex items-start gap-3"
        >
          <component
            :is="iconFor(event.state)"
            class="mt-0.5 size-5 shrink-0"
            :class="colorClass(event.state)"
          />
          <div class="min-w-0 flex-1 space-y-1">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <p class="text-sm font-medium">{{ event.title }}</p>
              <span
                v-if="event.timestamp"
                class="text-xs text-muted-foreground"
              >
                {{ formatDateTime(event.timestamp) }}
              </span>
            </div>
            <p class="text-sm text-muted-foreground">{{ event.description }}</p>
            <p
              v-if="event.actor"
              class="text-xs text-muted-foreground"
            >
              Oleh {{ event.actor }}
            </p>
            <p
              v-if="event.note"
              class="rounded-md border border-destructive/30 bg-destructive-soft px-3 py-2 text-xs text-destructive"
            >
              {{ event.note }}
            </p>
          </div>
        </li>
      </ol>
    </CardContent>
  </Card>
</template>
