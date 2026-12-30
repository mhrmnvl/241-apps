<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import {
  isAgendaSummary,
  isAlbumSummary,
  isPostSummary,
  type HomepageItem,
  type HomepageSection,
} from '@/features/homepage'
import { postPublicPath } from '../utils/publicLinks'

const props = defineProps<{
  sections: HomepageSection[]
  loading: boolean
  unavailable: boolean
}>()

const emit = defineEmits<{
  retry: []
}>()

const SECTION_META: Record<string, { title: string; href: string }> = {
  berita: { title: 'Berita Terbaru', href: '/news' },
  pengumuman: { title: 'Pengumuman Resmi', href: '/announcements' },
  agenda: { title: 'Agenda Terdekat', href: '/agenda' },
  galeri: { title: 'Galeri Kegiatan', href: '/gallery' },
}

const populatedSections = computed(() =>
  [...props.sections]
    .sort((a, b) => a.displayOrder - b.displayOrder)
    .filter((section) => section.items.length > 0)
    .map((section) => {
      const meta = SECTION_META[section.key] ?? {
        title: section.key,
        href: '/news',
      }
      return {
        ...section,
        title: meta.title,
        viewAllHref: meta.href,
        featured: section.items[0],
        rest: section.items.slice(1),
      }
    }),
)

function itemHref(item: HomepageItem): string {
  if (isAgendaSummary(item)) return `/agenda/${item.slug}`
  if (isAlbumSummary(item)) return `/gallery/${item.slug}`
  if (isPostSummary(item)) return postPublicPath(item.type, item.slug)
  return '/news'
}

function itemCover(item: HomepageItem): string | null {
  return item.coverImageUrl ?? null
}

function itemMetaText(item: HomepageItem): string {
  if (isAgendaSummary(item)) {
    return `${formatDate(item.startTime, 'long')} · ${item.location}`
  }
  if (isAlbumSummary(item)) {
    return `${formatDate(item.eventDate, 'long')} · ${item.photoCount} foto`
  }
  if (isPostSummary(item)) {
    return formatDate(item.publishedAt, 'long')
  }
  return ''
}

function itemSummaryText(item: HomepageItem): string {
  if (isAgendaSummary(item)) return item.location
  if (isAlbumSummary(item)) return item.description ?? ''
  if (isPostSummary(item)) return item.summary
  return ''
}
</script>

<template>
  <section
    id="kabar"
    class="feed-section"
    aria-labelledby="portal-feed-heading"
  >
    <div class="feed-inner">
      <h2
        id="portal-feed-heading"
        class="landing-heading"
      >
        Kabar dari madrasah
      </h2>

      <div
        v-if="loading"
        role="status"
        class="feed-state"
      >
        Memuat kabar dan agenda terbaru...
      </div>

      <ServiceUnavailable
        v-else-if="unavailable"
        subject="Kabar dan agenda"
        message="Periksa koneksi internet, lalu coba lagi."
        :retry="() => emit('retry')"
      />

      <div
        v-else-if="populatedSections.length === 0"
        class="feed-state"
      >
        <p>
          Belum ada berita, pengumuman, agenda, atau galeri yang diterbitkan.
        </p>
        <div class="feed-empty-links">
          <Button
            variant="outline"
            as-child
            ><RouterLink to="/news"> Buka Arsip Berita </RouterLink></Button
          >
          <Button
            variant="outline"
            as-child
            ><RouterLink to="/agenda"> Buka Arsip Agenda </RouterLink></Button
          >
        </div>
      </div>

      <div
        v-else
        class="feed-groups"
      >
        <div
          v-for="section in populatedSections"
          :key="section.key"
          class="feed-group"
        >
          <div class="feed-group-head">
            <h3 class="feed-group-title">{{ section.title }}</h3>
            <Button
              variant="link"
              as-child
              ><RouterLink :to="section.viewAllHref">
                Lihat semua
              </RouterLink></Button
            >
          </div>

          <div
            class="feed-layout"
            :class="{ 'feed-layout--with-list': section.rest.length > 0 }"
          >
            <RouterLink
              :to="itemHref(section.featured)"
              class="feed-featured-card"
            >
              <div
                v-if="itemCover(section.featured)"
                class="marker-photo"
              >
                <img
                  :src="itemCover(section.featured)!"
                  :alt="section.featured.title"
                  width="640"
                  height="360"
                  loading="lazy"
                  class="feed-featured-img"
                />
              </div>
              <div class="feed-featured-body">
                <p class="feed-item-date">
                  {{ itemMetaText(section.featured) }}
                </p>
                <h4 class="feed-featured-title">
                  {{ section.featured.title }}
                </h4>
                <p
                  v-if="itemSummaryText(section.featured)"
                  class="feed-featured-summary"
                >
                  {{ itemSummaryText(section.featured) }}
                </p>
              </div>
            </RouterLink>

            <ul
              v-if="section.rest.length > 0"
              class="feed-compact-list"
            >
              <li
                v-for="item in section.rest"
                :key="item.id"
              >
                <RouterLink
                  :to="itemHref(item)"
                  class="feed-compact-link"
                >
                  <div
                    v-if="itemCover(item)"
                    class="marker-photo"
                  >
                    <img
                      :src="itemCover(item)!"
                      alt=""
                      width="640"
                      height="426"
                      loading="lazy"
                    />
                  </div>
                  <div>
                    <span class="feed-compact-title">{{ item.title }}</span>
                    <span class="feed-item-date">{{ itemMetaText(item) }}</span>
                  </div>
                </RouterLink>
              </li>
            </ul>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
