<script setup lang="ts">
import {
  formatDate,
  formatDateTimeRange,
  toDateInput,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { CalendarDays, MapPin } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { daysUntil } from '@/shared/utils/dayMath'
import type { AgendaSummary } from '../types'

const props = defineProps<{ entry: AgendaSummary }>()
const when = computed(() =>
  formatDateTimeRange(
    props.entry.startTime,
    props.entry.endTime,
    'weekdayLong',
  ),
)

const leaf = computed(() => formatDate(props.entry.startTime).split(' '))

const wait = computed(() => {
  const { startTime, endTime } = props.entry
  const now = Date.now()
  if (Date.parse(endTime) < now) return ''
  const days = daysUntil(toDateInput(startTime), todayWib())
  if (days > 1) return `${days} hari lagi`
  if (days === 1) return 'Besok'
  return Date.parse(startTime) <= now ? 'Sedang berlangsung' : 'Hari ini'
})
</script>

<template>
  <RouterLink
    :to="`/agenda/${entry.slug}`"
    class="group link-card flex flex-col"
  >
    <span
      v-if="entry.coverImageUrl"
      class="marker-photo"
    >
      <img
        :src="entry.coverImageUrl"
        :alt="entry.title"
        loading="lazy"
      />
    </span>

    <div class="flex flex-1 gap-4 p-5">
      <span
        class="date-leaf"
        aria-hidden="true"
      >
        <strong>{{ leaf[0] }}</strong>
        {{ leaf[1] }}
      </span>
      <div class="flex min-w-0 flex-1 flex-col gap-2">
        <h3 class="card-heading group-hover:text-primary">
          {{ entry.title }}
        </h3>

        <Badge
          v-if="wait"
          variant="secondary"
          class="self-start"
        >
          {{ wait }}
        </Badge>

        <p class="flex items-center gap-1.5 text-sm text-muted-foreground">
          <CalendarDays class="size-4 shrink-0" />
          {{ when }}
        </p>
        <p class="flex items-center gap-1.5 text-sm text-muted-foreground">
          <MapPin class="size-4 shrink-0" />
          {{ entry.location }}
        </p>
      </div>
    </div>
  </RouterLink>
</template>
