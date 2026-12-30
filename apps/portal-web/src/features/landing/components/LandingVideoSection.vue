<script setup lang="ts">
import { CirclePlay } from '@lucide/vue'
import tourImage from '../assets/coretan-school-tour.svg'
import LandingSectionHead from './LandingSectionHead.vue'
</script>

<template>
  <section
    class="video-section"
    aria-labelledby="video-heading"
  >
    <LandingSectionHead
      id="video-heading"
      title="Lihat madrasah dari dekat"
      lead="Tur singkat ke kelas, masjid, dan lapangan."
    />
    <div class="video-slot">
      <img
        :src="tourImage"
        alt=""
        width="720"
        height="372"
        loading="lazy"
        class="video-poster"
      />
      <p class="video-pending marker-frame marker-panel marker-panel--white">
        <CirclePlay aria-hidden="true" />
        Video profil akan diputar di sini.
      </p>
    </div>
  </section>
</template>
