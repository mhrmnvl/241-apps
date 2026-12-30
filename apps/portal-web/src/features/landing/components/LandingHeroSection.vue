<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import type { SchoolProfileHero } from '../types'
import { safeActionUrl } from '../utils/publicLinks'

const props = defineProps<{
  hero: SchoolProfileHero
}>()

const lastWord = computed(() => /\S+$/.exec(props.hero.headline)?.[0] ?? '')
const headingStart = computed(() =>
  props.hero.headline.slice(0, -lastWord.value.length),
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
          {{ hero.description }}
        </p>

        <div class="hero-cta-row">
          <Button
            as="a"
            :href="primaryHref"
            :target="isExternalPrimary ? '_blank' : undefined"
            :rel="isExternalPrimary ? 'noopener noreferrer' : undefined"
          >
            {{ hero.primaryCtaLabel }}
          </Button>
          <Button
            as-child
            variant="outline"
          >
            <RouterLink to="/students#kurikulum">Lihat kurikulum</RouterLink>
          </Button>
        </div>
        <p
          class="marker-note hero-note"
          aria-hidden="true"
        >
          Calon siswa
        </p>
      </div>

      <div class="hero-photo marker-photo">
        <img
          src="/hero/tahfidz.webp"
          alt="Siswa belajar Al-Qur’an bersama guru"
          width="1600"
          height="1066"
          fetchpriority="high"
        />
      </div>
    </div>
  </section>
</template>
