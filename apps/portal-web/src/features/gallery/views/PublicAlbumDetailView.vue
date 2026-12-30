<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { NotFoundView } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { ServiceRequestError } from '@/shared/api/clients'
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import AlbumLightboxModal from '../components/AlbumLightboxModal.vue'
import { usePublicAlbumInfiniteQuery } from '../composables/useGallery'
import { ServiceUnavailable } from '@mts241alikhlash/ui'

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

  <ServiceUnavailable
    v-else-if="albumQuery.isError.value || !album"
    subject="Album"
    message="Periksa koneksi internet, lalu coba lagi."
    :retry="albumQuery.refetch"
  />

  <div
    v-else
    class="space-y-6"
  >
    <PublicPageHead :title="album.title">
      <template #lead>
        <p class="page-facts">
          <RouterLink to="/gallery">Galeri</RouterLink>
          <span>{{ formatDate(album.eventDate, 'long') }}</span>
          <span>{{ album.photoCount }} foto</span>
        </p>
      </template>
      <p v-if="album.description">{{ album.description }}</p>
    </PublicPageHead>

    <div
      class="grid grid-cols-2 items-start gap-4 sm:grid-cols-3 lg:grid-cols-4"
    >
      <button
        v-for="(photo, index) in photos"
        :key="photo.id"
        type="button"
        class="photo-thumb marker-photo cursor-pointer"
        :aria-label="`Buka foto: ${photo.altText}`"
        @click="lightboxIndex = index"
      >
        <img
          :src="photo.imageUrl"
          :alt="photo.altText"
          loading="lazy"
          decoding="async"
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
