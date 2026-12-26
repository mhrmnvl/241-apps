<script setup lang="ts">
import { formatDateTimeRange } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { CalendarDays, MapPin } from '@lucide/vue'
import { RouterLink, useRoute } from 'vue-router'
import { NotFoundView } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@/shared/api/clients'
import SafePortalHtml from '@/shared/components/SafePortalHtml.vue'
import { usePublicAgendaDetailQuery } from '../composables/useAgenda'

const route = useRoute()
const slug = computed(() => String(route.params.slug ?? ''))
const detailQuery = usePublicAgendaDetailQuery(slug)
const entry = computed(() => detailQuery.data.value ?? null)

const isNotFound = computed(() => {
  const err = detailQuery.error.value
  return err instanceof ServiceRequestError && err.response.status === 404
})
</script>

<template>
  <p
    v-if="detailQuery.isPending.value"
    class="text-center text-sm text-muted-foreground"
  >
    Memuat…
  </p>

  <NotFoundView v-else-if="isNotFound" />

  <div
    v-else-if="detailQuery.isError.value || !entry"
    role="alert"
    class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
  >
    Agenda sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
  </div>

  <article
    v-else
    class="mx-auto max-w-3xl space-y-6"
  >
    <header class="space-y-3">
      <RouterLink
        to="/agenda"
        class="text-xs font-medium text-primary hover:underline"
      >
        Agenda
      </RouterLink>
      <h1 class="text-3xl font-bold tracking-tight">{{ entry.title }}</h1>
      <div class="space-y-1 text-sm text-muted-foreground">
        <p class="flex items-center gap-2">
          <CalendarDays class="size-4 shrink-0" />
          {{
            formatDateTimeRange(entry.startTime, entry.endTime, 'weekdayLong')
          }}
        </p>
        <p class="flex items-center gap-2">
          <MapPin class="size-4 shrink-0" />
          {{ entry.location }}
        </p>
      </div>
    </header>

    <figure
      v-if="entry.coverImageUrl"
      class="overflow-hidden rounded-lg border"
    >
      <img
        :src="entry.coverImageUrl"
        :alt="entry.title"
        class="w-full object-cover"
      />
    </figure>

    <SafePortalHtml :html="entry.description" />
  </article>
</template>
