<script setup lang="ts">
import { formatDateRange } from '@mts241alikhlash/web-shared/utils/format'
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { imageUrl } from '../composables/useLandingContent'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
import type { ActiveWaveDto, LandingHeroContent } from '../types'
import LandingLines from './LandingLines.vue'

const props = withDefaults(
  defineProps<{
    wave: ActiveWaveDto | null
    loading: boolean
    error: boolean
    content?: LandingHeroContent
  }>(),
  { content: () => LANDING_DEFAULTS.hero },
)

const waveLabel = computed(() => {
  if (!props.wave) return null
  return {
    academicYear: props.wave.academicYear,
    name: props.wave.name,
    range: formatDateRange(props.wave.startDate, props.wave.endDate, 'long'),
  }
})
</script>

<template>
  <section class="bg-[#f5f2e9] py-12 sm:py-16 lg:py-20">
    <div
      class="mx-auto grid max-w-7xl items-center gap-6 px-4 sm:px-6 lg:grid-cols-[1.05fr_0.95fr] lg:gap-12 lg:px-8"
    >
      <div class="space-y-6">
        <p
          class="text-xs font-semibold tracking-wider text-[#836d29] uppercase"
        >
          {{ content.eyebrow }}
        </p>

        <h1
          class="font-[Georgia,serif] text-4xl leading-[1.06] font-normal tracking-tight text-[#203f73] sm:text-5xl lg:text-6xl"
        >
          <LandingLines :lines="content.titleLines" />
        </h1>

        <p class="max-w-lg text-base leading-7 text-slate-700">
          {{ content.description }}
        </p>

        <div
          v-if="!loading && !error && waveLabel"
          class="inline-flex flex-wrap items-center gap-2 rounded-xl border border-[#203f73]/15 bg-white/80 px-4 py-2 text-xs text-[#203f73]"
        >
          <span class="font-semibold">{{ waveLabel.name }}</span>
          <span
            v-if="waveLabel.academicYear"
            class="text-slate-600"
          >
            · {{ waveLabel.academicYear }}
          </span>
          <span class="text-slate-600">· {{ waveLabel.range }}</span>
        </div>

        <div class="flex flex-wrap items-center gap-4">
          <Button
            as-child
            size="lg"
            class="min-h-12 bg-[#203f73] px-6 text-white hover:bg-[#162d53]"
          >
            <RouterLink to="/login">{{ content.registerLabel }}</RouterLink>
          </Button>
          <a
            href="#alur"
            class="inline-flex min-h-11 items-center text-sm font-semibold text-[#203f73] underline decoration-[#836d29] decoration-2 underline-offset-4"
          >
            {{ content.guideLabel }}
          </a>
        </div>

        <a
          href="#kehidupan"
          class="inline-flex items-center gap-3 pt-2 text-xs font-medium text-slate-600 hover:text-[#203f73]"
        >
          <span
            class="h-px w-8 bg-[#836d29]"
            aria-hidden="true"
          />
          {{ content.exploreLabel }}
        </a>
      </div>

      <div class="grid gap-4 sm:grid-cols-2">
        <figure
          class="overflow-hidden rounded-2xl bg-white shadow-sm ring-1 ring-black/5 sm:col-span-2"
        >
          <img
            :src="imageUrl(content.schoolPhoto.image)"
            :alt="content.schoolPhoto.alt"
            width="1600"
            height="1066"
            fetchpriority="high"
            class="aspect-[16/10] w-full object-cover"
          />
          <figcaption class="px-4 py-3 text-xs text-slate-600">
            {{ content.schoolPhoto.caption }}
          </figcaption>
        </figure>

        <figure
          class="overflow-hidden rounded-2xl bg-white shadow-sm ring-1 ring-black/5"
        >
          <img
            :src="imageUrl(content.studyPhoto.image)"
            :alt="content.studyPhoto.alt"
            width="1600"
            height="1066"
            class="aspect-[4/3] w-full object-cover"
          />
          <figcaption class="flex items-center justify-between px-4 py-3">
            <span class="text-xs font-semibold text-[#203f73]">
              {{ content.studyPhoto.title }}
            </span>
            <span class="text-xs text-[#836d29]">
              {{ content.studyPhoto.tag }}
            </span>
          </figcaption>
        </figure>

        <div
          class="flex flex-col justify-between rounded-2xl bg-[#203f73] p-6 text-white"
        >
          <p class="font-[Georgia,serif] text-2xl leading-snug text-[#e5cc87]">
            <LandingLines :lines="content.photoNoteLines" />
          </p>
          <p class="mt-4 text-xs leading-5 text-slate-200">
            MTs Persis 241 Al-Ikhlash
          </p>
        </div>
      </div>
    </div>
  </section>
</template>
