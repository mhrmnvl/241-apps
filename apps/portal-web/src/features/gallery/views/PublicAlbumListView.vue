<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Images } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import {
  queryInt,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import PagePagination from '@/shared/components/PagePagination.vue'
import { usePublicAlbumsQuery } from '../composables/useGallery'

const page = useQueryState('page', queryInt(1))

const albumsQuery = usePublicAlbumsQuery(
  computed(() => ({ page: page.value, limit: 12 })),
)

const items = computed(() => albumsQuery.data.value?.data ?? [])
const total = computed(() => albumsQuery.data.value?.meta.total ?? 0)
const limit = computed(() => albumsQuery.data.value?.meta.limit ?? 12)
</script>

<template>
  <div class="space-y-6">
    <header class="space-y-1">
      <h1 class="text-2xl font-semibold tracking-tight">Galeri</h1>
      <p class="text-sm text-muted-foreground">
        Dokumentasi kegiatan MTs Persis 241 Al-Ikhlash.
      </p>
    </header>

    <p
      v-if="albumsQuery.isPending.value"
      class="text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <div
      v-else-if="albumsQuery.isError.value"
      role="alert"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Galeri sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
    </div>

    <div
      v-else-if="items.length === 0"
      class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
    >
      Belum ada album galeri.
    </div>

    <template v-else>
      <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
        <RouterLink
          v-for="album in items"
          :key="album.id"
          :to="`/gallery/${album.slug}`"
          class="group flex flex-col overflow-hidden rounded-lg border transition-colors hover:border-primary/50"
        >
          <div class="aspect-[16/9] overflow-hidden bg-muted">
            <img
              v-if="album.coverImageUrl"
              :src="album.coverImageUrl"
              :alt="album.title"
              loading="lazy"
              class="h-full w-full object-cover transition-transform group-hover:scale-105"
            />
            <div
              v-else
              class="flex h-full items-center justify-center text-muted-foreground"
            >
              <Images class="size-8" />
            </div>
          </div>

          <div class="flex flex-1 flex-col gap-1 p-4">
            <h2 class="font-semibold leading-snug group-hover:text-primary">
              {{ album.title }}
            </h2>
            <p class="text-xs text-muted-foreground">
              {{ formatDate(album.eventDate, 'long') }} ·
              {{ album.photoCount }} foto
            </p>
          </div>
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
