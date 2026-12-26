<script setup lang="ts">
import { ChevronRight } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import type { UpcomingAgenda } from '../types'
import LauncherAgendaList from './LauncherAgendaList.vue'

defineProps<{
  today: string
  hijri: string
  time: string
  greeting: string
  firstName: string | null
  fullName: string
  initials: string
  username: string
  appCount: number
  agenda: readonly UpcomingAgenda[] | null
  agendaLoaded: boolean
}>()

const query = defineModel<string>('query', { required: true })
</script>

<template>
  <section
    class="relative flex min-h-80 flex-col gap-6 overflow-hidden rounded-2xl bg-primary p-6 text-primary-foreground shadow-none"
  >
    <span
      aria-hidden="true"
      class="pointer-events-none absolute -top-24 -right-20 size-72 rounded-full bg-white/10"
    />
    <img
      src="/logo.webp"
      alt=""
      aria-hidden="true"
      class="pointer-events-none absolute -right-10 -bottom-10 size-72 object-contain opacity-10 brightness-0 invert"
    />
    <div class="relative space-y-4">
      <div class="flex items-center justify-between gap-4">
        <div class="min-w-0 space-y-0.5">
          <p class="text-base font-medium">{{ today }}</p>
          <p class="text-sm text-primary-foreground/75">{{ hijri }}</p>
        </div>
        <p
          class="shrink-0 text-4xl font-semibold tracking-tight tabular-nums md:text-5xl"
        >
          {{ time }}
        </p>
      </div>
      <div class="space-y-1">
        <h1 class="text-3xl font-semibold tracking-tight md:text-4xl">
          {{ greeting
          }}<template v-if="firstName">,<br />{{ firstName }}</template>
        </h1>
        <p
          v-if="appCount > 0"
          class="text-sm text-primary-foreground/80"
        >
          Anda punya akses ke {{ appCount }} aplikasi.
        </p>
      </div>
    </div>

    <LauncherAgendaList
      :items="agenda"
      :loaded="agendaLoaded"
    />

    <RouterLink
      :to="{ name: 'profile-view' }"
      class="group relative flex items-center gap-3 rounded-xl bg-white/10 p-3 transition-colors hover:bg-white/15 focus-visible:ring-2 focus-visible:ring-white focus-visible:outline-none"
    >
      <span
        class="flex size-11 shrink-0 items-center justify-center rounded-full bg-card text-base font-semibold text-primary"
        aria-hidden="true"
      >
        {{ initials }}
      </span>
      <span class="min-w-0 flex-1">
        <span class="block truncate text-sm font-semibold">
          {{ fullName }}
        </span>
        <span
          class="block truncate text-xs text-primary-foreground/70 tabular-nums"
        >
          {{ username }}
        </span>
      </span>
      <span
        class="flex shrink-0 items-center gap-1 text-xs font-medium text-primary-foreground/80 group-hover:text-primary-foreground"
      >
        Profil saya
        <ChevronRight
          class="size-4 transition-transform group-hover:translate-x-0.5"
          aria-hidden="true"
        />
      </span>
    </RouterLink>

    <div class="relative mt-auto">
      <SearchInput
        v-if="appCount > 0"
        v-model="query"
        label="Cari aplikasi"
        class="sm:w-full [&_input]:h-10 [&_input]:border-transparent [&_input]:bg-card [&_input]:text-foreground"
      />
    </div>
  </section>
</template>
