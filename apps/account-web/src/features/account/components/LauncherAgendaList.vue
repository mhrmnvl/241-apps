<script setup lang="ts">
import {
  formatDate,
  formatTime,
  formatWeekday,
} from '@mts241alikhlash/web-shared/utils/format'
import type { UpcomingAgenda } from '../types'

defineProps<{
  items: readonly UpcomingAgenda[] | null
  loaded: boolean
}>()

const dayAndMonth = (iso: string) => formatDate(iso).split(' ')
</script>

<template>
  <div
    v-if="loaded"
    class="relative space-y-2"
  >
    <h2 class="text-xs font-medium text-primary-foreground/70">
      Agenda terdekat
    </h2>
    <p
      v-if="!items"
      role="alert"
      class="rounded-xl bg-white/10 px-3 py-3 text-sm text-primary-foreground/80"
    >
      Agenda madrasah belum bisa dimuat.
    </p>
    <p
      v-else-if="!items.length"
      class="rounded-xl bg-white/10 px-3 py-3 text-sm text-primary-foreground/80"
    >
      Belum ada agenda madrasah dalam waktu dekat.
    </p>
    <ul
      v-else
      class="space-y-1.5"
    >
      <li
        v-for="item in items"
        :key="item.id"
        class="flex items-center gap-3 rounded-xl bg-white/10 p-2 pr-3"
      >
        <time
          :datetime="item.startTime"
          class="flex w-11 shrink-0 flex-col items-center rounded-lg bg-card py-1 text-primary"
        >
          <span class="text-base leading-tight font-semibold tabular-nums">
            {{ dayAndMonth(item.startTime)[0] }}
          </span>
          <span class="text-xs leading-tight font-medium">
            {{ dayAndMonth(item.startTime)[1] }}
          </span>
        </time>
        <span class="min-w-0 flex-1">
          <span class="block truncate text-sm font-medium">
            {{ item.title }}
          </span>
          <span class="block truncate text-xs text-primary-foreground/70">
            {{ formatWeekday(item.startTime) }} {{ formatTime(item.startTime)
            }}<template v-if="item.location"> · {{ item.location }}</template>
          </span>
        </span>
      </li>
    </ul>
  </div>
</template>
