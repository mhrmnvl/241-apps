<script setup lang="ts">
import { ArrowLeft, ArrowRight } from '@lucide/vue'
import { computed } from 'vue'
import { useInView } from '../composables/useInView'
import { useLoopCarousel } from '../composables/useLoopCarousel'
import type { CommunityStory, LandingStoriesContent } from '../types'

const KIND_LABELS: Record<CommunityStory['kind'], string> = {
  STUDENT: 'Cerita siswa',
  PARENT: 'Cerita orang tua',
  ALUMNI: 'Cerita alumni',
}

const props = defineProps<{
  content: LandingStoriesContent
  stories: CommunityStory[]
}>()

const canScroll = computed(() => props.stories.length > 1)
const { bindTrack, current, middleCopy, onScroll, go, goTo, loop } =
  useLoopCarousel(props.stories.length)
const slides = computed(() => loop(props.stories))
const { target, visible } = useInView()

function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? '')
    .join('')
}
</script>

<template>
  <section
    id="cerita"
    :ref="target"
    class="scroll-mt-14 bg-[#f5f2e9] py-14 sm:py-20"
    aria-labelledby="stories-title"
  >
    <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
      <div class="grid gap-4 lg:grid-cols-[1.2fr_0.8fr] lg:items-end lg:gap-6">
        <div class="space-y-2">
          <p
            class="text-xs font-semibold tracking-wider text-[#836d29] uppercase"
          >
            {{ content.label }}
          </p>
          <h2
            id="stories-title"
            class="max-w-xl font-[Georgia,serif] text-4xl leading-[1.1] font-normal tracking-tight text-[#203f73] sm:text-5xl"
          >
            {{ content.title }}
          </h2>
        </div>
        <p class="max-w-md text-sm leading-7 text-slate-700">
          {{ content.description }}
        </p>
      </div>

      <div
        class="mt-10 transition duration-500"
        :class="
          visible ? 'translate-y-0 opacity-100' : 'translate-y-4 opacity-0'
        "
      >
        <div
          :ref="bindTrack"
          class="flex snap-x snap-mandatory gap-4 overflow-x-auto pb-2"
          role="region"
          aria-label="Cerita keluarga MTs Persis 241 Al-Ikhlash"
          :tabindex="canScroll ? 0 : undefined"
          @scroll.passive="onScroll"
        >
          <figure
            v-for="story in slides"
            :key="`${story.copy}-${story.id}`"
            class="flex w-full shrink-0 snap-center flex-col justify-between rounded-2xl bg-white p-6 shadow-sm ring-1 ring-black/5 md:w-[48%] lg:w-[32%]"
            :aria-hidden="story.copy === middleCopy ? undefined : 'true'"
          >
            <div class="space-y-4">
              <p class="text-xs font-semibold text-[#836d29]">
                {{ KIND_LABELS[story.kind] }}
              </p>
              <blockquote
                class="font-[Georgia,serif] text-base leading-7 wrap-anywhere whitespace-pre-line text-[#203f73]"
              >
                “{{ story.body }}”
              </blockquote>
            </div>

            <figcaption
              class="mt-6 flex items-center gap-3 border-t border-slate-100 pt-4"
            >
              <span
                class="grid size-11 shrink-0 place-items-center rounded-full bg-[#203f73] text-xs font-semibold text-[#e5cc87]"
              >
                {{ initials(story.name) }}
              </span>
              <div class="min-w-0">
                <p class="wrap-anywhere text-sm font-semibold text-[#203f73]">
                  {{ story.name }}
                </p>
                <p
                  v-if="story.detail"
                  class="wrap-anywhere text-xs text-slate-600"
                >
                  {{ story.detail }}
                </p>
              </div>
            </figcaption>
          </figure>
        </div>

        <div
          v-if="canScroll"
          class="mt-4 flex items-center justify-between gap-4"
        >
          <div class="flex min-w-0 flex-wrap items-center gap-2">
            <button
              v-for="(story, idx) in stories"
              :key="story.id"
              type="button"
              class="h-2.5 rounded-full transition-all"
              :class="
                idx === current ? 'w-6 bg-[#203f73]' : 'w-2.5 bg-[#203f73]/25'
              "
              :aria-label="`Cerita ${idx + 1}`"
              @click="goTo(idx)"
            />
          </div>
          <div class="flex shrink-0 items-center gap-2">
            <button
              type="button"
              class="inline-flex size-10 items-center justify-center rounded-full border border-[#203f73]/25 bg-white text-[#203f73]"
              aria-label="Cerita sebelumnya"
              @click="go(-1)"
            >
              <ArrowLeft
                class="size-4"
                aria-hidden="true"
              />
            </button>
            <button
              type="button"
              class="inline-flex size-10 items-center justify-center rounded-full border border-[#203f73]/25 bg-white text-[#203f73]"
              aria-label="Cerita berikutnya"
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
    </div>
  </section>
</template>
