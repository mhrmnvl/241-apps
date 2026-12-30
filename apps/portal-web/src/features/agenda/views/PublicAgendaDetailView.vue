<script setup lang="ts">
import { formatDateTimeRange } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { CalendarDays, CalendarPlus, MapPin } from '@lucide/vue'
import { RouterLink, useRoute } from 'vue-router'
import { NotFoundView } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { ServiceRequestError } from '@/shared/api/clients'
import SafePortalHtml from '@/shared/components/SafePortalHtml.vue'
import ShareLinks from '@/shared/components/ShareLinks.vue'
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import { usePublicAgendaDetailQuery } from '../composables/useAgenda'
import { calendarHref } from '../utils/calendarFile'
import { ServiceUnavailable } from '@mts241alikhlash/ui'

const route = useRoute()
const slug = computed(() => String(route.params.slug ?? ''))
const detailQuery = usePublicAgendaDetailQuery(slug)
const entry = computed(() => detailQuery.data.value ?? null)

const calendarUrl = computed(() =>
  entry.value ? calendarHref([entry.value]) : '',
)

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

  <ServiceUnavailable
    v-else-if="detailQuery.isError.value || !entry"
    subject="Agenda"
    message="Periksa koneksi internet, lalu coba lagi."
    :retry="detailQuery.refetch"
  />

  <article v-else>
    <PublicPageHead
      :title="entry.title"
      class="page-head--reading"
    >
      <template #lead>
        <p class="page-facts">
          <RouterLink to="/agenda">Agenda</RouterLink>
        </p>
      </template>
      <p class="flex items-center gap-2">
        <CalendarDays class="size-4 shrink-0" />
        {{ formatDateTimeRange(entry.startTime, entry.endTime, 'weekdayLong') }}
      </p>
      <p class="flex items-center gap-2">
        <MapPin class="size-4 shrink-0" />
        {{ entry.location }}
      </p>
      <Button
        as="a"
        variant="outline"
        :href="calendarUrl"
        :download="`${entry.slug}.ics`"
      >
        <CalendarPlus />
        Simpan ke kalender
      </Button>
    </PublicPageHead>

    <div class="mx-auto max-w-3xl space-y-6">
      <figure
        v-if="entry.coverImageUrl"
        class="marker-photo photo-whole"
      >
        <img
          :src="entry.coverImageUrl"
          :alt="entry.title"
        />
      </figure>

      <SafePortalHtml :html="entry.description" />

      <ShareLinks
        :key="entry.slug"
        :title="entry.title"
      />
    </div>
  </article>
</template>
