<script setup lang="ts">
import type { UpcomingAgenda } from '../types'

defineProps<{
  items: readonly UpcomingAgenda[]
  loaded: boolean
}>()

const agendaDay = new Intl.DateTimeFormat('id-ID', { day: '2-digit' })
const agendaMonth = new Intl.DateTimeFormat('id-ID', { month: 'short' })
const agendaWhen = new Intl.DateTimeFormat('id-ID', {
  weekday: 'long',
  hour: '2-digit',
  minute: '2-digit',
})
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
      v-if="!items.length"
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
            {{ agendaDay.format(new Date(item.startTime)) }}
          </span>
          <span class="text-xs leading-tight font-medium">
            {{ agendaMonth.format(new Date(item.startTime)) }}
          </span>
        </time>
        <span class="min-w-0 flex-1">
          <span class="block truncate text-sm font-medium">
            {{ item.title }}
          </span>
          <span class="block truncate text-xs text-primary-foreground/70">
            {{ agendaWhen.format(new Date(item.startTime))
            }}<template v-if="item.location"> · {{ item.location }}</template>
          </span>
        </span>
      </li>
    </ul>
  </div>
</template>
