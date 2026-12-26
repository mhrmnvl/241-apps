<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  queryInt,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import PagePagination from '@/shared/components/PagePagination.vue'
import { usePublicPostsListQuery } from '../composables/usePublicPosts'

const scope = useQueryState(
  'scope',
  queryEnum(['active', 'archive'] as const, 'active'),
)
const page = useQueryState('page', queryInt(1))

const postsQuery = usePublicPostsListQuery(
  computed(() => ({
    type: 'PENGUMUMAN',
    scope: scope.value,
    page: page.value,
    limit: 12,
  })),
)

function selectScope(next: 'active' | 'archive') {
  scope.value = next
  page.value = 1
}

const items = computed(() => postsQuery.data.value?.data ?? [])
const total = computed(() => postsQuery.data.value?.meta.total ?? 0)
const limit = computed(() => postsQuery.data.value?.meta.limit ?? 12)
</script>

<template>
  <div class="space-y-6">
    <header class="space-y-1">
      <h1 class="text-2xl font-semibold tracking-tight">Pengumuman</h1>
      <p class="text-sm text-muted-foreground">
        Pengumuman resmi dari MTs Persis 241 Al-Ikhlash.
      </p>
    </header>

    <div class="flex items-center gap-2">
      <Button
        :variant="scope === 'active' ? 'default' : 'outline'"
        size="sm"
        @click="selectScope('active')"
      >
        Berlaku
      </Button>
      <Button
        :variant="scope === 'archive' ? 'default' : 'outline'"
        size="sm"
        @click="selectScope('archive')"
      >
        Arsip
      </Button>
    </div>

    <p
      v-if="postsQuery.isPending.value"
      class="text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <div
      v-else-if="postsQuery.isError.value"
      role="alert"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Pengumuman sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
    </div>

    <div
      v-else-if="items.length === 0"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Belum ada pengumuman
      {{ scope === 'active' ? 'yang berlaku.' : 'di arsip.' }}
    </div>

    <template v-else>
      <div class="space-y-3">
        <RouterLink
          v-for="item in items"
          :key="item.id"
          :to="`/announcements/${item.slug}`"
          class="block rounded-lg border p-4 transition-colors hover:border-primary/50"
        >
          <div class="flex flex-wrap items-center gap-2">
            <Badge
              v-if="item.isPinned"
              variant="destructive"
            >
              Penting
            </Badge>
            <Badge
              v-if="item.category"
              variant="secondary"
            >
              {{ item.category.name }}
            </Badge>
            <span class="text-xs text-muted-foreground">
              {{ formatDate(item.publishedAt, 'long') }}
            </span>
          </div>
          <h2 class="mt-2 font-semibold leading-snug">{{ item.title }}</h2>
          <p class="mt-1 line-clamp-2 text-sm text-muted-foreground">
            {{ item.summary }}
          </p>
        </RouterLink>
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
