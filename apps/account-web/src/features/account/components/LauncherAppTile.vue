<script setup lang="ts">
import { computed } from 'vue'
import { AppWindow, ArrowUpRight } from '@lucide/vue'
import { LAUNCHER_DETAILS } from '../catalog/launcherCatalog'
import type { LauncherTile } from '../types'

const props = defineProps<{
  app: LauncherTile
}>()

const detail = computed(() => LAUNCHER_DETAILS[props.app.key])
</script>

<template>
  <li>
    <a
      :href="app.url"
      :class="[
        'group relative flex h-full flex-col gap-4 overflow-hidden rounded-2xl border bg-card bg-linear-to-br to-card p-4 shadow-none transition hover:-translate-y-0.5 hover:border-primary/30 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
        detail?.wash,
      ]"
    >
      <span class="relative flex items-start justify-between gap-2">
        <span
          :class="[
            'flex size-11 items-center justify-center rounded-xl text-white md:size-12',
            detail?.tile ?? 'bg-muted-foreground',
          ]"
        >
          <component
            :is="detail?.icon ?? AppWindow"
            class="size-5"
            aria-hidden="true"
          />
        </span>
        <ArrowUpRight
          class="size-4 text-muted-foreground transition group-hover:translate-x-0.5 group-hover:-translate-y-0.5 group-hover:text-primary"
          aria-hidden="true"
        />
      </span>
      <span class="relative space-y-1">
        <span class="block font-semibold md:text-base">{{ app.label }}</span>
        <span
          v-if="detail"
          class="line-clamp-3 block text-xs text-muted-foreground md:text-sm"
        >
          {{ detail.description }}
        </span>
      </span>
      <span
        class="relative mt-auto w-fit rounded-full border bg-card/80 px-2 py-0.5 text-xs text-muted-foreground"
      >
        {{ app.group }}
      </span>
      <component
        :is="detail?.icon ?? AppWindow"
        :class="[
          'pointer-events-none absolute -right-6 -bottom-6 size-32 opacity-[0.07] transition-transform duration-300 group-hover:scale-110 group-hover:-rotate-6',
          detail?.mark ?? 'text-muted-foreground',
        ]"
        aria-hidden="true"
      />
    </a>
  </li>
</template>
