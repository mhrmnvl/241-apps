<script setup lang="ts">
import { computed } from 'vue'
import { CalendarPlus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  queryInt,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import PagePagination from '@/shared/components/PagePagination.vue'
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import AcademicEntries from '../components/AcademicEntries.vue'
import AgendaCard from '../components/AgendaCard.vue'
import { usePublicAgendasQuery } from '../composables/useAgenda'
import { calendarHref } from '../utils/calendarFile'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import { Empty, EmptyHeader, EmptyTitle } from '@mts241alikhlash/ui/empty'

const scope = useQueryState(
  'scope',
  queryEnum(['upcoming', 'past'] as const, 'upcoming'),
)
const page = useQueryState('page', queryInt(1))

const agendasQuery = usePublicAgendasQuery(
  computed(() => ({
    scope: scope.value,
    page: page.value,
    limit: 12,
  })),
)

const items = computed(() => agendasQuery.data.value?.data ?? [])
const total = computed(() => agendasQuery.data.value?.meta.total ?? 0)
const limit = computed(() => agendasQuery.data.value?.meta.limit ?? 12)

function selectScope(next: 'upcoming' | 'past') {
  scope.value = next
  page.value = 1
}
</script>

<template>
  <div class="space-y-6">
    <PublicPageHead title="Agenda">
      <p>Jadwal kegiatan dan acara MTs Persis 241 Al-Ikhlash.</p>
    </PublicPageHead>

    <div class="explorer-tabs items-center">
      <Button
        :variant="scope === 'upcoming' ? 'default' : 'outline'"
        :aria-pressed="scope === 'upcoming'"
        @click="selectScope('upcoming')"
      >
        Akan datang
      </Button>
      <Button
        :variant="scope === 'past' ? 'default' : 'outline'"
        :aria-pressed="scope === 'past'"
        @click="selectScope('past')"
      >
        Sudah berlangsung
      </Button>
      <Button
        v-if="scope === 'upcoming' && items.length > 0"
        as="a"
        variant="outline"
        class="sm:ml-auto"
        :href="calendarHref(items)"
        download="agenda-madrasah.ics"
      >
        <CalendarPlus />
        Simpan {{ items.length }} agenda ke kalender
      </Button>
    </div>

    <p
      v-if="agendasQuery.isPending.value"
      class="text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <PartUnavailable
      v-else-if="agendasQuery.isError.value"
      subject="Halaman ini"
      :retry="agendasQuery.refetch"
    />

    <Empty v-else-if="items.length === 0"
      ><EmptyHeader
        ><EmptyTitle>
          Belum ada agenda
          {{
            scope === 'upcoming'
              ? 'yang akan datang.'
              : 'yang telah berlangsung.'
          }}
        </EmptyTitle></EmptyHeader
      ></Empty
    >

    <template v-else>
      <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
        <AgendaCard
          v-for="entry in items"
          :key="entry.id"
          :entry="entry"
        />
      </div>

      <PagePagination
        :page="page"
        :total="total"
        :limit="limit"
        @update:page="page = $event"
      />
    </template>

    <AcademicEntries
      :key="scope"
      :scope="scope"
    />
  </div>
</template>
