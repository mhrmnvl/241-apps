<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import RowHints from '@/shared/components/RowHints.vue'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { sectionHref } from '../data/landingSections'
import type { SchoolProfileHeroSlide } from '../types'
import { DEFAULT_MEDIA_BASE, resolveSlideImageUrl } from '../utils/publicLinks'

const props = withDefaults(
  defineProps<{
    slides: SchoolProfileHeroSlide[]
    mediaUrlBase?: string
    mediaUrls?: Record<string, string>
    isSummary?: boolean
  }>(),
  {
    mediaUrlBase: DEFAULT_MEDIA_BASE,
  },
)

const FALLBACK_SLIDE: SchoolProfileHeroSlide = {
  fileId: null,
  builtInSrc: '/hero/baiat.webp',
  title: 'Kegiatan Madrasah',
  caption: 'Keseharian belajar dan pembinaan siswa di madrasah.',
  alt: 'Kegiatan siswa MTs Persis 241 Al-Ikhlash',
}

const SUMMARY_LENGTH = 3

const selectedIndex = ref(0)

const photos = computed(() =>
  (props.slides.length > 0 ? props.slides : [FALLBACK_SLIDE])
    .slice(0, props.isSummary ? SUMMARY_LENGTH : undefined)
    .map((slide) => ({
      ...slide,
      src: resolveSlideImageUrl(slide, props.mediaUrlBase, props.mediaUrls),
    })),
)

const activeIndex = computed(() => selectedIndex.value % photos.value.length)
</script>

<template>
  <section
    :id="isSummary ? 'keseharian' : 'foto'"
    class="photos-section"
    aria-labelledby="photos-heading"
  >
    <div class="photos-head">
      <h2
        id="photos-heading"
        class="landing-heading"
      >
        Keseharian di madrasah
      </h2>
      <Button
        v-if="isSummary"
        as-child
        variant="link"
      >
        <RouterLink :to="sectionHref('foto')">Lihat semua foto</RouterLink>
      </Button>
    </div>

    <div
      class="photo-collage"
      role="region"
      aria-labelledby="photos-heading"
    >
      <figure
        v-for="(photo, index) in photos"
        :key="`${index}-${photo.src}`"
        class="photo-item"
        :class="{ 'photo-item--selected': index === activeIndex }"
      >
        <div class="marker-photo">
          <img
            :src="photo.src"
            :alt="photo.alt"
            width="1600"
            height="1066"
            loading="lazy"
            class="photo-image"
          />
        </div>
        <figcaption>
          <p class="photo-title">{{ photo.title }}</p>
          <p
            v-if="photo.caption"
            class="photo-caption"
          >
            {{ photo.caption }}
          </p>
        </figcaption>
      </figure>
    </div>

    <div
      v-if="photos.length > 1"
      class="photo-choices sliding-row"
      aria-label="Pilih foto"
    >
      <button
        v-for="(photo, index) in photos"
        :key="`${index}-${photo.src}`"
        type="button"
        class="photo-choice"
        :aria-pressed="index === activeIndex"
        @click="selectedIndex = index"
      >
        <span class="marker-photo">
          <img
            :src="photo.src"
            alt=""
            width="1600"
            height="1066"
            loading="lazy"
          />
        </span>
        {{ photo.title }}
      </button>
      <RowHints />
    </div>
  </section>
</template>
