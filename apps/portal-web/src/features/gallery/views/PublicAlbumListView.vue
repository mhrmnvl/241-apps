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
import PublicPageHead from '@/shared/components/PublicPageHead.vue'
import { usePublicAlbumsQuery } from '../composables/useGallery'
import { Empty, EmptyHeader, EmptyTitle } from '@mts241alikhlash/ui/empty'
import { ServiceUnavailable } from '@mts241alikhlash/ui'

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
    <PublicPageHead title="Galeri">
      <p>Dokumentasi kegiatan MTs Persis 241 Al-Ikhlash.</p>
    </PublicPageHead>

    <p
      v-if="albumsQuery.isPending.value"
      class="text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <ServiceUnavailable
      v-else-if="albumsQuery.isError.value"
      subject="Galeri"
      message="Periksa koneksi internet, lalu coba lagi."
      :retry="albumsQuery.refetch"
    />

    <Empty v-else-if="items.length === 0"
      ><EmptyHeader
        ><EmptyTitle> Belum ada album galeri. </EmptyTitle></EmptyHeader
      ></Empty
    >

    <template v-else>
      <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
        <RouterLink
          v-for="album in items"
          :key="album.id"
          :to="`/gallery/${album.slug}`"
          class="group link-card flex flex-col"
        >
          <span
            v-if="album.coverImageUrl"
            class="marker-photo"
          >
            <img
              :src="album.coverImageUrl"
              :alt="album.title"
              loading="lazy"
            />
          </span>
          <span
            v-else
            class="flex justify-center pt-8 text-muted-foreground"
          >
            <Images class="size-8" />
          </span>

          <div class="flex flex-1 flex-col gap-1 p-5">
            <h2 class="card-heading group-hover:text-primary">
              {{ album.title }}
            </h2>
            <p class="text-sm text-muted-foreground">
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
