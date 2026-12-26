<script setup lang="ts">
import { computed } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  queryInt,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import PagePagination from '@/shared/components/PagePagination.vue'
import AgendaCard from '../components/AgendaCard.vue'
import { usePublicAgendasQuery } from '../composables/useAgenda'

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
    <header class="space-y-1">
      <h1 class="text-2xl font-semibold tracking-tight">Agenda</h1>
      <p class="text-sm text-muted-foreground">
        Jadwal kegiatan dan acara MTs Persis 241 Al-Ikhlash.
      </p>
    </header>

    <div class="flex items-center gap-2">
      <Button
        :variant="scope === 'upcoming' ? 'default' : 'outline'"
        size="sm"
        @click="selectScope('upcoming')"
      >
        Akan datang
      </Button>
      <Button
        :variant="scope === 'past' ? 'default' : 'outline'"
        size="sm"
        @click="selectScope('past')"
      >
        Sudah berlangsung
      </Button>
    </div>

    <p
      v-if="agendasQuery.isPending.value"
      class="text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <div
      v-else-if="agendasQuery.isError.value"
      role="alert"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Agenda sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
    </div>

    <div
      v-else-if="items.length === 0"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Belum ada agenda
      {{
        scope === 'upcoming' ? 'yang akan datang.' : 'yang telah berlangsung.'
      }}
    </div>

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
  </div>
</template>
