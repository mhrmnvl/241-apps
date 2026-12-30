<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { RouterLink } from 'vue-router'
import { SAMPLE_DOWNLOADS } from '../data/sampleAdmission'
import LandingSectionHead from './LandingSectionHead.vue'
</script>

<template>
  <section
    id="unduhan"
    class="downloads-section"
    aria-labelledby="downloads-heading"
  >
    <div class="brochure-introduction">
      <LandingSectionHead
        id="downloads-heading"
        title="Berkas untuk dibawa pulang"
        is-sample
      />
      <div class="brochure-summary">
        <h3 class="download-name">Brosur madrasah</h3>
        <p class="download-text">
          Satu lembar profil, selalu memakai data terbaru.
        </p>
        <Button
          variant="link"
          as-child
          ><RouterLink to="/brochure"> Buka dan cetak </RouterLink></Button
        >
      </div>
    </div>
    <div
      class="brochure-drawing"
      aria-hidden="true"
    >
      <img
        src="/logo.webp"
        alt=""
        width="76"
        height="76"
      />
    </div>
    <ul class="downloads">
      <li
        v-for="file in SAMPLE_DOWNLOADS"
        :key="file.name"
        class="download"
      >
        <h3 class="download-name">{{ file.name }}</h3>
        <p class="download-text">{{ file.text }}</p>
        <p class="download-state">Berkas belum tersedia</p>
      </li>
    </ul>
  </section>
</template>
