<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type {
  SchoolAcademicSnapshot,
  SchoolIdentitySnapshot,
  SchoolProfileEditorial,
} from '../types'
import {
  DEFAULT_MEDIA_BASE,
  resolveSlideImageUrl,
  safeActionUrl,
} from '../utils/publicLinks'

const props = withDefaults(
  defineProps<{
    editorial: SchoolProfileEditorial
    identity?: SchoolIdentitySnapshot | null
    academic?: SchoolAcademicSnapshot | null
    mediaUrlBase?: string
    mediaUrls?: Record<string, string>
  }>(),
  {
    identity: null,
    academic: null,
    mediaUrlBase: DEFAULT_MEDIA_BASE,
  },
)

const activeIndex = ref(0)

const FALLBACK_SLIDE = {
  fileId: null,
  builtInSrc: '/hero/baiat.webp',
  title: 'Kegiatan Madrasah',
  caption: 'Keseharian belajar dan pembinaan santri di madrasah.',
  alt: 'Kegiatan santri MTs Persis 241 Al-Ikhlash',
}

const slides = computed(() =>
  props.editorial.hero.slides.length > 0
    ? props.editorial.hero.slides
    : [FALLBACK_SLIDE],
)

watch(
  () => slides.value.length,
  (len) => {
    if (activeIndex.value >= len) activeIndex.value = 0
  },
)

const currentSlide = computed(
  () => slides.value[activeIndex.value] ?? slides.value[0] ?? FALLBACK_SLIDE,
)

const currentSlideSrc = computed(() =>
  resolveSlideImageUrl(currentSlide.value, props.mediaUrlBase, props.mediaUrls),
)

const kickerLine = computed(() => {
  const parts: string[] = []
  if (props.academic?.academicYear?.name) {
    parts.push(`Tahun Ajaran ${props.academic.academicYear.name}`)
  }
  if (props.identity?.nsm) {
    parts.push(`NSM ${props.identity.nsm}`)
  }
  if (props.identity?.npsn) {
    parts.push(`NPSN ${props.identity.npsn}`)
  }
  return parts.length > 0 ? parts.join(' · ') : 'MTs Persis 241 Al-Ikhlash'
})

const primaryHref = computed(() =>
  safeActionUrl(props.editorial.hero.primaryCtaUrl),
)
const isExternalPrimary = computed(() =>
  /^https?:\/\//i.test(primaryHref.value),
)

function prevSlide() {
  activeIndex.value =
    (activeIndex.value - 1 + slides.value.length) % slides.value.length
}

function nextSlide() {
  activeIndex.value = (activeIndex.value + 1) % slides.value.length
}
</script>

<template>
  <section class="hero-section">
    <div class="hero-inner">
      <div class="hero-copy">
        <p class="hero-kicker">
          {{ kickerLine }}
        </p>
        <h1 class="hero-headline">
          {{ editorial.hero.headline }}
        </h1>
        <p class="hero-description">
          {{ editorial.hero.description }}
        </p>

        <div class="hero-cta-row">
          <a
            :href="primaryHref"
            :target="isExternalPrimary ? '_blank' : undefined"
            :rel="isExternalPrimary ? 'noopener noreferrer' : undefined"
            class="hero-cta-primary"
          >
            {{ editorial.hero.primaryCtaLabel }}
          </a>
          <a
            href="#kurikulum"
            class="hero-cta-secondary"
          >
            Jelajahi Kurikulum
          </a>
        </div>
      </div>

      <div class="hero-media">
        <figure class="hero-frame">
          <img
            :src="currentSlideSrc"
            :alt="currentSlide.alt"
            width="1600"
            height="1066"
            fetchpriority="high"
            class="hero-image"
          />
          <figcaption class="hero-caption">
            <div class="hero-caption-copy">
              <p class="hero-caption-title">{{ currentSlide.title }}</p>
              <p
                v-if="currentSlide.caption"
                class="hero-caption-text"
              >
                {{ currentSlide.caption }}
              </p>
            </div>
            <div
              v-if="slides.length > 1"
              class="hero-slide-controls"
            >
              <button
                type="button"
                class="hero-slide-btn"
                aria-label="Foto sebelumnya"
                @click="prevSlide"
              >
                Sebelumnya
              </button>
              <span class="hero-slide-counter">
                {{ activeIndex + 1 }} / {{ slides.length }}
              </span>
              <button
                type="button"
                class="hero-slide-btn"
                aria-label="Foto berikutnya"
                @click="nextSlide"
              >
                Berikutnya
              </button>
            </div>
          </figcaption>
        </figure>
      </div>
    </div>
  </section>
</template>
