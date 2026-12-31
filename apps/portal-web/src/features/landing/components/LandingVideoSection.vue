<script setup lang="ts">
import { CirclePlay } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, nextTick, ref, useTemplateRef } from 'vue'
import tourImage from '../assets/coretan-school-tour.svg'
import type { SchoolProfileVideo } from '../types'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ video: SchoolProfileVideo }>()

const isPlaying = ref(false)
const player = useTemplateRef<HTMLIFrameElement>('player')
const address = computed(
  () =>
    `https://www.youtube-nocookie.com/embed/${encodeURIComponent(props.video.videoId)}?autoplay=1&rel=0`,
)

async function play() {
  isPlaying.value = true
  await nextTick()
  player.value?.focus()
}
</script>

<template>
  <section
    id="video"
    class="video-section"
    aria-labelledby="video-heading"
  >
    <LandingSectionHead
      id="video-heading"
      title="Video profil madrasah"
      :lead="video.title"
    />
    <div class="video-slot">
      <iframe
        v-if="isPlaying"
        ref="player"
        class="video-player"
        :src="address"
        :title="video.title"
        allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
        allowfullscreen
        referrerpolicy="strict-origin-when-cross-origin"
      />
      <template v-else>
        <img
          :src="tourImage"
          alt=""
          width="720"
          height="372"
          loading="lazy"
          class="video-poster"
        />
        <Button
          class="video-play"
          type="button"
          @click="play"
        >
          <CirclePlay aria-hidden="true" />
          Putar video
        </Button>
      </template>
    </div>
  </section>
</template>
