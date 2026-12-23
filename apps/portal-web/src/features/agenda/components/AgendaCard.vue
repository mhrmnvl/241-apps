<script setup lang="ts">
import { formatDateTimeRange } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { CalendarDays, MapPin } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import type { AgendaSummary } from '../types'

const props = defineProps<{ entry: AgendaSummary }>()
const when = computed(() =>
  formatDateTimeRange(
    props.entry.startTime,
    props.entry.endTime,
    'weekdayLong',
  ),
)
</script>

<template>
  <RouterLink
    :to="`/agenda/${entry.slug}`"
    class="group flex flex-col overflow-hidden rounded-lg border bg-card transition-colors hover:border-primary/50"
  >
    <div
      v-if="entry.coverImageUrl"
      class="aspect-[16/9] overflow-hidden bg-muted"
    >
      <img
        :src="entry.coverImageUrl"
        :alt="entry.title"
        loading="lazy"
        class="h-full w-full object-cover transition-transform group-hover:scale-105"
      />
    </div>

    <div class="flex flex-1 flex-col gap-2 p-4">
      <h3 class="font-semibold leading-snug group-hover:text-primary">
        {{ entry.title }}
      </h3>

      <p class="flex items-center gap-1.5 text-xs text-muted-foreground">
        <CalendarDays class="size-3.5 shrink-0" />
        {{ when }}
      </p>
      <p class="flex items-center gap-1.5 text-xs text-muted-foreground">
        <MapPin class="size-3.5 shrink-0" />
        {{ entry.location }}
      </p>
    </div>
  </RouterLink>
</template>
