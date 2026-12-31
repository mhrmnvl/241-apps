<script setup lang="ts">
import { RouterLink } from 'vue-router'

const SIGNPOSTS = [
  {
    to: '/activities',
    label: 'Kegiatan',
    text: 'Sehari di madrasah, foto, ekskul, prestasi, cerita, dan mading.',
  },
  {
    to: '/admission',
    label: 'Info PPDB',
    text: 'Kenal MTs, cara mendaftar, kunjungan, dan tanya jawab.',
  },
]
</script>

<template>
  <section
    id="lanjut"
    class="way-on-section"
    aria-labelledby="way-on-heading"
  >
    <h2
      id="way-on-heading"
      class="landing-heading"
    >
      Kenali madrasah lebih dekat
    </h2>
    <ul class="signposts">
      <li
        v-for="{ to, label, text } in SIGNPOSTS"
        :key="to"
      >
        <RouterLink
          :to="to"
          class="signpost"
        >
          <span class="signpost-name">{{ label }}</span>
          <span class="signpost-text">{{ text }}</span>
        </RouterLink>
      </li>
    </ul>
  </section>
</template>
