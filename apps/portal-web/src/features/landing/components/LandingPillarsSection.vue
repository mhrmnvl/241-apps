<script setup lang="ts">
import characterUrl from '../assets/coretan-character.svg'
import scienceUrl from '../assets/coretan-science.svg'
import shariaUrl from '../assets/coretan-sharia.svg'

const PILLARS = [
  {
    title: 'Ilmu syariah',
    text: "Al-Qur'an Hadis, Akidah Akhlak, Fikih, dan Bahasa Arab dipelajari di kelas. Hafalan berjalan lewat program tahfidz.",
    image: shariaUrl,
  },
  {
    title: 'Akhlak',
    text: "Adab dilatih lewat kebiasaan: bai'at yang menumbuhkan kedisiplinan dan mabit yang membina iman serta karakter.",
    image: characterUrl,
  },
  {
    title: 'Sains',
    text: 'Matematika, IPA, dan pelajaran umum lain mengikuti kurikulum nasional, berdampingan dengan pelajaran agama.',
    image: scienceUrl,
  },
]
</script>

<template>
  <section
    class="pillars-section"
    aria-labelledby="pillars-heading"
  >
    <h2
      id="pillars-heading"
      class="landing-heading"
    >
      Tiga hal yang tumbuh bersama setiap hari
    </h2>
    <ul class="pillars-row">
      <li
        v-for="pillar in PILLARS"
        :key="pillar.title"
        class="pillar"
      >
        <div class="pillar-figure">
          <img
            :src="pillar.image"
            alt=""
            width="120"
            height="112"
            loading="lazy"
            class="pillar-image"
          />
        </div>
        <h3 class="pillar-title">{{ pillar.title }}</h3>
        <p class="pillar-text">{{ pillar.text }}</p>
      </li>
    </ul>
  </section>
</template>
