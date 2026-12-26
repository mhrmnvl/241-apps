<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { NotFoundView } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { ServiceRequestError } from '@/shared/api/clients'
import AlbumLightboxModal from '../components/AlbumLightboxModal.vue'
import { usePublicAlbumInfiniteQuery } from '../composables/useGallery'

const route = useRoute()
const slug = computed(() => String(route.params.slug ?? ''))
const albumQuery = usePublicAlbumInfiniteQuery(slug)

const album = computed(() => albumQuery.data.value?.pages[0] ?? null)
const photos = computed(
  () => albumQuery.data.value?.pages.flatMap((page) => page.photos.data) ?? [],
)
const isNotFound = computed(() => {
  const err = albumQuery.error.value
  return err instanceof ServiceRequestError && err.response.status === 404
})

const lightboxIndex = ref<number | null>(null)
</script>

<template>
  <p
    v-if="albumQuery.isPending.value && !album"
    class="text-center text-sm text-muted-foreground"
  >
    Memuat…
  </p>

  <NotFoundView v-else-if="isNotFound" />

  <div
    v-else-if="albumQuery.isError.value || !album"
    role="alert"
    class="rounded-lg border border-dashed p-6 text-center text-muted-foreground"
  >
    Album sedang tidak dapat dimuat. Silakan coba beberapa saat lagi.
  </div>

  <div
    v-else
    class="space-y-6"
  >
    <header class="space-y-2">
      <h1 class="text-3xl font-semibold leading-tight tracking-tight">
        {{ album.title }}
      </h1>
      <p class="text-sm text-muted-foreground">
        {{ formatDate(album.eventDate, 'long') }} · {{ album.photoCount }} foto
      </p>
      <p
        v-if="album.description"
        class="text-muted-foreground"
      >
        {{ album.description }}
      </p>
    </header>

    <div class="grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-4">
      <button
        v-for="(photo, index) in photos"
        :key="photo.id"
        type="button"
        class="overflow-hidden rounded-md"
        :aria-label="`Buka foto: ${photo.altText}`"
        @click="lightboxIndex = index"
      >
        <img
          :src="photo.imageUrl"
          :alt="photo.altText"
          loading="lazy"
          decoding="async"
          width="400"
          height="400"
          class="aspect-square w-full bg-muted object-cover transition-transform hover:scale-105"
        />
      </button>
    </div>

    <div
      v-if="albumQuery.hasNextPage.value"
      class="flex justify-center"
    >
      <Button
        variant="outline"
        :disabled="albumQuery.isFetchingNextPage.value"
        @click="() => void albumQuery.fetchNextPage()"
      >
        {{
          albumQuery.isFetchingNextPage.value ? 'Memuat…' : 'Muat lebih banyak'
        }}
      </Button>
    </div>

    <AlbumLightboxModal
      v-model:active-index="lightboxIndex"
      :photos="photos"
    />
  </div>
</template>
