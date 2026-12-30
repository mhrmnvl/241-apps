<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import type { LocalSearchHit, PublicSearchResult } from '../types'
import { postPublicPath } from '../utils/publicLinks'

const props = defineProps<{
  trimmedQuery: string
  localHits: LocalSearchHit[]
  remoteResult: PublicSearchResult
  remoteLoading: boolean
  remoteError: boolean
}>()

const emit = defineEmits<{
  close: []
  retry: []
}>()

const SHORTCUTS = [
  { label: 'Kurikulum & Mapel', to: '/students#kurikulum' },
  { label: 'Berita Madrasah', to: '/news' },
  { label: 'Pengumuman', to: '/announcements' },
  { label: 'Agenda Kegiatan', to: '/agenda' },
  { label: 'Galeri Foto', to: '/gallery' },
]

const localGroup = computed(() => ({
  heading: 'Profil & Kurikulum',
  items: props.localHits.map(({ id, title, category, to }) => ({
    id,
    title,
    meta: category,
    to,
  })),
}))

const remoteGroups = computed(() => {
  const { posts, pages, agendas, albums } = props.remoteResult
  return [
    {
      heading: 'Berita, Artikel & Pengumuman',
      items: posts.map(({ id, title, summary, type, slug }) => ({
        id,
        title,
        meta: summary,
        to: postPublicPath(type, slug),
      })),
    },
    {
      heading: 'Halaman Informasi',
      items: pages.map(({ id, title, summary, slug }) => ({
        id,
        title,
        meta: summary,
        to: `/${slug}`,
      })),
    },
    {
      heading: 'Agenda Kegiatan',
      items: agendas.map(({ id, title, location, slug }) => ({
        id,
        title,
        meta: location,
        to: `/agenda/${slug}`,
      })),
    },
    {
      heading: 'Galeri Foto',
      items: albums.map(({ id, title, photoCount, slug }) => ({
        id,
        title,
        meta: `${photoCount} foto`,
        to: `/gallery/${slug}`,
      })),
    },
  ]
})

const shownGroups = computed(() =>
  [
    localGroup.value,
    ...(props.remoteLoading || props.remoteError ? [] : remoteGroups.value),
  ].filter(({ items }) => items.length > 0),
)
</script>

<template>
  <div class="search-results">
    <div v-if="trimmedQuery.length === 0">
      <p class="search-group-heading">Pintasan Cepat</p>
      <div class="search-chip-row">
        <Button
          v-for="shortcut in SHORTCUTS"
          :key="shortcut.to"
          variant="outline"
          as-child
          ><RouterLink
            :to="shortcut.to"
            @click="emit('close')"
          >
            {{ shortcut.label }}
          </RouterLink></Button
        >
      </div>
    </div>

    <template v-else>
      <section
        v-for="group in shownGroups"
        :key="group.heading"
        class="search-group"
      >
        <p class="search-group-heading">{{ group.heading }}</p>
        <ul class="search-list">
          <li
            v-for="item in group.items"
            :key="item.id"
          >
            <RouterLink
              :to="item.to"
              class="search-item-link"
              @click="emit('close')"
            >
              <span class="search-item-title">{{ item.title }}</span>
              <span class="search-item-meta">{{ item.meta }}</span>
            </RouterLink>
          </li>
        </ul>
      </section>

      <p
        v-if="remoteLoading"
        role="status"
        class="search-status"
      >
        Memuat hasil pencarian dari arsip portal...
      </p>
      <ServiceUnavailable
        v-else-if="remoteError"
        subject="Arsip berita dan halaman"
        message="Periksa koneksi internet, lalu coba lagi."
        :retry="() => emit('retry')"
      />
      <p
        v-else-if="trimmedQuery.length === 1 && shownGroups.length === 0"
        class="search-status"
      >
        Ketik minimal 2 huruf untuk mencari berita, pengumuman, agenda, dan
        halaman.
      </p>
      <p
        v-else-if="shownGroups.length === 0"
        class="search-status"
      >
        Tidak ada hasil yang cocok untuk "{{ trimmedQuery }}". Coba kata kunci
        lain seperti mata pelajaran, ekstrakurikuler, atau berita.
      </p>
    </template>
  </div>
</template>
