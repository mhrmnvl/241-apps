<script setup lang="ts">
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

const hasAnyResult = computed(
  () =>
    props.localHits.length > 0 ||
    props.remoteResult.posts.length > 0 ||
    props.remoteResult.pages.length > 0 ||
    props.remoteResult.agendas.length > 0 ||
    props.remoteResult.albums.length > 0,
)
</script>

<template>
  <div class="search-results">
    <div
      v-if="trimmedQuery.length === 0"
      class="search-quick-links"
    >
      <p class="search-group-heading">Pintasan Cepat</p>
      <div class="search-chip-row">
        <RouterLink
          to="/#kurikulum"
          class="search-chip"
          @click="emit('close')"
        >
          Kurikulum &amp; Mapel
        </RouterLink>
        <RouterLink
          to="/news"
          class="search-chip"
          @click="emit('close')"
        >
          Berita Madrasah
        </RouterLink>
        <RouterLink
          to="/announcements"
          class="search-chip"
          @click="emit('close')"
        >
          Pengumuman
        </RouterLink>
        <RouterLink
          to="/agenda"
          class="search-chip"
          @click="emit('close')"
        >
          Agenda Kegiatan
        </RouterLink>
        <RouterLink
          to="/gallery"
          class="search-chip"
          @click="emit('close')"
        >
          Galeri Foto
        </RouterLink>
      </div>
    </div>

    <template v-else>
      <section
        v-if="localHits.length > 0"
        class="search-group"
      >
        <p class="search-group-heading">Profil &amp; Kurikulum</p>
        <ul class="search-list">
          <li
            v-for="hit in localHits"
            :key="hit.id"
          >
            <RouterLink
              :to="hit.to"
              class="search-item-link"
              @click="emit('close')"
            >
              <span class="search-item-title">{{ hit.title }}</span>
              <span class="search-item-meta">{{ hit.category }}</span>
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

      <div
        v-else-if="remoteError"
        class="search-error"
      >
        <p>Gagal mencari di arsip berita dan halaman.</p>
        <button
          type="button"
          class="search-retry-btn"
          @click="emit('retry')"
        >
          Coba lagi
        </button>
      </div>

      <template v-else>
        <section
          v-if="remoteResult.posts.length > 0"
          class="search-group"
        >
          <p class="search-group-heading">Berita, Artikel &amp; Pengumuman</p>
          <ul class="search-list">
            <li
              v-for="post in remoteResult.posts"
              :key="post.id"
            >
              <RouterLink
                :to="postPublicPath(post.type, post.slug)"
                class="search-item-link"
                @click="emit('close')"
              >
                <span class="search-item-title">{{ post.title }}</span>
                <span class="search-item-meta">{{ post.summary }}</span>
              </RouterLink>
            </li>
          </ul>
        </section>

        <section
          v-if="remoteResult.pages.length > 0"
          class="search-group"
        >
          <p class="search-group-heading">Halaman Informasi</p>
          <ul class="search-list">
            <li
              v-for="page in remoteResult.pages"
              :key="page.id"
            >
              <RouterLink
                :to="`/${page.slug}`"
                class="search-item-link"
                @click="emit('close')"
              >
                <span class="search-item-title">{{ page.title }}</span>
                <span class="search-item-meta">{{ page.summary }}</span>
              </RouterLink>
            </li>
          </ul>
        </section>

        <section
          v-if="remoteResult.agendas.length > 0"
          class="search-group"
        >
          <p class="search-group-heading">Agenda Kegiatan</p>
          <ul class="search-list">
            <li
              v-for="agenda in remoteResult.agendas"
              :key="agenda.id"
            >
              <RouterLink
                :to="`/agenda/${agenda.slug}`"
                class="search-item-link"
                @click="emit('close')"
              >
                <span class="search-item-title">{{ agenda.title }}</span>
                <span class="search-item-meta">{{ agenda.location }}</span>
              </RouterLink>
            </li>
          </ul>
        </section>

        <section
          v-if="remoteResult.albums.length > 0"
          class="search-group"
        >
          <p class="search-group-heading">Galeri Foto</p>
          <ul class="search-list">
            <li
              v-for="album in remoteResult.albums"
              :key="album.id"
            >
              <RouterLink
                :to="`/gallery/${album.slug}`"
                class="search-item-link"
                @click="emit('close')"
              >
                <span class="search-item-title">{{ album.title }}</span>
                <span class="search-item-meta"
                  >{{ album.photoCount }} foto</span
                >
              </RouterLink>
            </li>
          </ul>
        </section>

        <p
          v-if="trimmedQuery.length >= 2 && !hasAnyResult"
          class="search-empty"
        >
          Tidak ada hasil yang cocok untuk "{{ trimmedQuery }}". Coba kata kunci
          lain seperti mata pelajaran, ekstrakurikuler, atau berita.
        </p>
        <p
          v-else-if="trimmedQuery.length === 1 && localHits.length === 0"
          class="search-status"
        >
          Ketik minimal 2 huruf untuk mencari berita, pengumuman, agenda, dan
          halaman.
        </p>
      </template>
    </template>
  </div>
</template>
