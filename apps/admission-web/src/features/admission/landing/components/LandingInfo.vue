<script setup lang="ts">
import { Expand } from '@lucide/vue'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { computed, ref } from 'vue'
import { imageUrl } from '../composables/useLandingContent'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
import type { LandingInfoContent, LandingPoster } from '../types'

withDefaults(defineProps<{ content?: LandingInfoContent }>(), {
  content: () => LANDING_DEFAULTS.info,
})

const selectedPoster = ref<LandingPoster | null>(null)
const dialogOpen = computed({
  get: () => selectedPoster.value !== null,
  set: (value: boolean) => {
    if (!value) selectedPoster.value = null
  },
})
</script>

<template>
  <section
    v-if="content.posters.length > 0"
    id="informasi"
    class="scroll-mt-14 bg-white py-14 sm:py-20"
    aria-labelledby="landing-info-title"
  >
    <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
      <div class="max-w-2xl space-y-2">
        <h2
          id="landing-info-title"
          class="font-[Georgia,serif] text-4xl leading-[1.1] font-normal tracking-tight text-[#203f73] sm:text-5xl"
        >
          {{ content.title }}
        </h2>
        <p class="text-sm leading-7 text-slate-700">
          {{ content.description }}
        </p>
      </div>

      <ul class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <li
          v-for="(poster, index) in content.posters"
          :key="`${poster.alt}-${index}`"
        >
          <button
            type="button"
            class="group block w-full overflow-hidden rounded-2xl bg-[#f5f2e9] text-left shadow-sm ring-1 ring-black/5"
            @click="selectedPoster = poster"
          >
            <img
              :src="imageUrl(poster.image)"
              :alt="poster.alt"
              loading="lazy"
              class="aspect-[4/5] w-full object-cover transition-transform duration-300 group-hover:scale-105"
            />
            <div class="flex items-center justify-between gap-2 p-4">
              <p class="text-sm font-medium text-[#203f73]">
                {{ poster.caption ?? poster.alt }}
              </p>
              <Expand
                class="size-4 shrink-0 text-[#836d29]"
                aria-hidden="true"
              />
            </div>
          </button>
        </li>
      </ul>
    </div>

    <Dialog v-model:open="dialogOpen">
      <DialogContent class="sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{{
            selectedPoster?.caption ?? content.title
          }}</DialogTitle>
          <DialogDescription>{{ selectedPoster?.alt }}</DialogDescription>
        </DialogHeader>
        <img
          v-if="selectedPoster"
          :src="imageUrl(selectedPoster.image)"
          :alt="selectedPoster.alt"
          class="max-h-[75vh] w-full rounded-lg object-contain"
        />
      </DialogContent>
    </Dialog>
  </section>
</template>
