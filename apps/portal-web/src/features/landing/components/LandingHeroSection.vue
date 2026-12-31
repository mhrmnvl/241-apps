<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { sectionHref } from '../data/landingSections'
import type { SchoolProfileHero } from '../types'
import { resolveSlideImageUrl, safeActionUrl } from '../utils/publicLinks'
import { unbroken } from '../utils/unbroken'

const props = defineProps<{
  hero: SchoolProfileHero
  mediaUrls?: Record<string, string>
  hasCurriculum?: boolean
}>()

const photo = computed(() => props.hero.slides[0])
const headline = computed(() => unbroken(props.hero.headline))
const lastWord = computed(() => /\S+$/.exec(headline.value)?.[0] ?? '')
const headingStart = computed(() =>
  headline.value.slice(0, -lastWord.value.length),
)
const primaryHref = computed(() => safeActionUrl(props.hero.primaryCtaUrl))
const isExternalPrimary = computed(() =>
  /^https?:\/\//i.test(primaryHref.value),
)
</script>

<template>
  <section class="hero-section">
    <div class="hero-inner">
      <div class="hero-copy">
        <h1 class="hero-headline">
          {{ headingStart }}<span class="marker-title">{{ lastWord }}</span>
        </h1>
        <p class="hero-description">
          {{ unbroken(hero.description) }}
        </p>

        <div class="hero-cta-row">
          <Button
            as="a"
            class="max-w-full whitespace-normal wrap-anywhere text-center"
            :href="primaryHref"
            :target="isExternalPrimary ? '_blank' : undefined"
            :rel="isExternalPrimary ? 'noopener noreferrer' : undefined"
          >
            {{ hero.primaryCtaLabel }}
          </Button>
          <Button
            v-if="hasCurriculum"
            as-child
            variant="outline"
          >
            <RouterLink :to="sectionHref('kurikulum')"
              >Lihat kurikulum</RouterLink
            >
          </Button>
        </div>
        <p
          class="marker-note hero-note"
          aria-hidden="true"
        >
          Calon siswa
        </p>
      </div>

      <div
        v-if="photo"
        class="hero-photo marker-photo"
      >
        <img
          :src="resolveSlideImageUrl(photo, undefined, mediaUrls)"
          :alt="photo.alt"
          width="1600"
          height="1066"
          fetchpriority="high"
        />
      </div>
    </div>
  </section>
</template>
