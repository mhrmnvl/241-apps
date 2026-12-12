<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { RouterLink } from 'vue-router'
import { imageUrl } from '../composables/useLandingContent'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
import type { LandingClosingContent } from '../types'

withDefaults(defineProps<{ content?: LandingClosingContent }>(), {
  content: () => LANDING_DEFAULTS.closing,
})
</script>

<template>
  <section
    class="grid bg-[#203f73] text-white sm:grid-cols-[0.85fr_1.15fr] lg:grid-cols-2"
    aria-labelledby="closing-title"
  >
    <div class="min-w-0">
      <img
        :src="imageUrl(content.photo.image)"
        :alt="content.photo.alt"
        loading="lazy"
        class="aspect-[16/9] h-full w-full object-cover sm:aspect-auto"
      />
    </div>
    <div class="flex flex-col justify-center px-6 py-12 sm:px-10 lg:px-16">
      <h2
        id="closing-title"
        class="font-[Georgia,serif] text-3xl leading-[1.08] font-normal tracking-tight sm:text-5xl"
      >
        {{ content.title }}
      </h2>
      <p class="mt-6 max-w-md text-sm leading-7 text-slate-200">
        {{ content.description }}
      </p>
      <div class="mt-6 flex flex-col items-start gap-3">
        <Button
          as-child
          size="lg"
          class="min-h-12 bg-[#e5cc87] px-6 font-semibold text-[#162d53] hover:bg-[#f0db9f]"
        >
          <RouterLink to="/login">{{ content.registerLabel }}</RouterLink>
        </Button>
        <a
          href="#persyaratan"
          class="inline-flex min-h-11 items-center text-xs text-white underline underline-offset-4"
        >
          {{ content.requirementsLabel }}
        </a>
      </div>
    </div>
  </section>
</template>
