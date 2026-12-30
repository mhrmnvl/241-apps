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
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import { usePublicPostsListQuery } from '../composables/usePublicPosts'
import { Empty, EmptyHeader, EmptyTitle } from '@mts241alikhlash/ui/empty'
import { ServiceUnavailable } from '@mts241alikhlash/ui'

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
    <PublicPageHead title="Pengumuman">
      <p>Pengumuman resmi dari MTs Persis 241 Al-Ikhlash.</p>
    </PublicPageHead>

    <div class="explorer-tabs items-center">
      <Button
        :variant="scope === 'active' ? 'default' : 'outline'"
        :aria-pressed="scope === 'active'"
        @click="selectScope('active')"
      >
        Berlaku
      </Button>
      <Button
        :variant="scope === 'archive' ? 'default' : 'outline'"
        :aria-pressed="scope === 'archive'"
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

    <ServiceUnavailable
      v-else-if="postsQuery.isError.value"
      subject="Pengumuman"
      message="Periksa koneksi internet, lalu coba lagi."
      :retry="postsQuery.refetch"
    />

    <Empty v-else-if="items.length === 0"
      ><EmptyHeader
        ><EmptyTitle>
          Belum ada pengumuman
          {{ scope === 'active' ? 'yang berlaku.' : 'di arsip.' }}
        </EmptyTitle></EmptyHeader
      ></Empty
    >

    <template v-else>
      <div class="space-y-3">
        <RouterLink
          v-for="item in items"
          :key="item.id"
          :to="`/announcements/${item.slug}`"
          class="link-card flex flex-col gap-2 px-6 py-4"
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
            <span class="text-sm text-muted-foreground">
              {{ formatDate(item.publishedAt, 'long') }}
            </span>
          </div>
          <h2 class="card-heading">{{ item.title }}</h2>
          <p class="line-clamp-2 text-sm text-muted-foreground">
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
