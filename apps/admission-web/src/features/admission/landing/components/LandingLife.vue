<script setup lang="ts">
import { ArrowLeft, ArrowRight } from '@lucide/vue'
import { computed } from 'vue'
import { imageUrl } from '../composables/useLandingContent'
import { useLoopCarousel } from '../composables/useLoopCarousel'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
import type { LandingLifeContent } from '../types'
import LandingLines from './LandingLines.vue'

const props = withDefaults(defineProps<{ content?: LandingLifeContent }>(), {
  content: () => LANDING_DEFAULTS.life,
})

const photos = computed(() =>
  props.content.photos.map((photo) => ({
    ...photo,
    src: imageUrl(photo.image),
  })),
)

const { bindTrack, current, onScroll, go, loop } = useLoopCarousel(
  Math.max(props.content.photos.length, 1),
)
const loopedPhotos = computed(() => loop(photos.value))
const activePhoto = computed(
  () => photos.value[current.value] ?? photos.value[0],
)
</script>

<template>
  <section
    id="kehidupan"
    class="scroll-mt-14 bg-[#203f73] py-14 text-white sm:py-20"
    aria-labelledby="school-life-title"
  >
    <div
      class="mx-auto grid max-w-7xl gap-6 px-4 sm:px-6 lg:grid-cols-[0.85fr_1.15fr] lg:items-center lg:gap-12 lg:px-8"
    >
      <div class="space-y-6">
        <div class="space-y-3">
          <p
            class="text-xs font-semibold tracking-wider text-[#e5cc87] uppercase"
          >
            {{ content.label }}
          </p>
          <h2
            id="school-life-title"
            class="font-[Georgia,serif] text-3xl leading-[1.1] font-normal sm:text-5xl"
          >
            <LandingLines :lines="content.titleLines" />
          </h2>
          <p class="text-sm leading-7 text-slate-200">
            {{ content.description }}
          </p>
        </div>

        <div
          v-if="activePhoto"
          class="rounded-xl border border-white/15 bg-white/5 p-4"
          aria-live="polite"
        >
          <p class="text-sm font-semibold text-[#e5cc87]">
            {{ activePhoto.title }}
          </p>
          <p class="mt-1 text-sm leading-6 text-slate-200">
            {{ activePhoto.caption }}
          </p>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-4 pt-2">
          <div>
            <p class="text-xs text-slate-300">{{ content.footnote }}</p>
            <a
              href="#gelombang"
              class="mt-1 inline-flex min-h-9 items-center text-sm font-semibold text-[#e5cc87] underline underline-offset-4"
            >
              {{ content.linkLabel }}
            </a>
          </div>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="inline-flex size-11 items-center justify-center rounded-full border border-white/25 text-white hover:bg-white/10"
              aria-label="Foto sebelumnya"
              @click="go(-1)"
            >
              <ArrowLeft
                class="size-4"
                aria-hidden="true"
              />
            </button>
            <button
              type="button"
              class="inline-flex size-11 items-center justify-center rounded-full border border-white/25 text-white hover:bg-white/10"
              aria-label="Foto berikutnya"
              @click="go(1)"
            >
              <ArrowRight
                class="size-4"
                aria-hidden="true"
              />
            </button>
          </div>
        </div>
      </div>

      <div
        :ref="bindTrack"
        class="flex snap-x snap-mandatory gap-4 overflow-x-auto pb-2"
        role="region"
        aria-label="Foto kegiatan MTs Persis 241 Al-Ikhlash"
        tabindex="0"
        @scroll.passive="onScroll"
      >
        <figure
          v-for="(photo, index) in loopedPhotos"
          :key="`${photo.copy}-${photo.src}-${index}`"
          class="w-[82%] shrink-0 snap-center overflow-hidden rounded-2xl bg-white/10 sm:w-[70%]"
          :aria-hidden="photo.copy === 1 ? undefined : 'true'"
        >
          <img
            :src="photo.src"
            :alt="photo.copy === 1 ? photo.alt : ''"
            width="1600"
            height="1066"
            :loading="index === photos.length ? 'eager' : 'lazy'"
            class="aspect-[4/3] w-full object-cover"
          />
        </figure>
      </div>
    </div>
  </section>
</template>
