<script setup lang="ts">
import { LOGO_COLORS, LOGO_MEANINGS } from '../data/logoMeanings'
import { unbroken } from '../utils/unbroken'
import LandingSectionHead from './LandingSectionHead.vue'
</script>

<template>
  <section
    id="arti-logo"
    class="logo-section"
    aria-labelledby="logo-heading"
  >
    <LandingSectionHead
      id="logo-heading"
      title="Arti di balik logo kami"
      lead="Enam bentuk dalam satu gerbang, masing-masing punya makna."
    />
    <ul class="logo-meanings">
      <li
        v-for="{ title, text, drawing } in LOGO_MEANINGS"
        :key="title"
        class="logo-meaning"
      >
        <img
          :src="drawing"
          alt=""
          width="216"
          height="254"
          loading="lazy"
        />
        <h3 class="logo-title">{{ title }}</h3>
        <p>{{ unbroken(text) }}</p>
      </li>
    </ul>
    <h3 class="logo-title">Warna kami</h3>
    <ul class="logo-colors">
      <li
        v-for="{ title, text, drawing } in LOGO_COLORS"
        :key="title"
        class="logo-color"
      >
        <img
          :src="drawing"
          alt=""
          width="250"
          height="192"
          loading="lazy"
        />
        <div>
          <h4 class="logo-title">{{ title }}</h4>
          <p>{{ text }}</p>
        </div>
      </li>
    </ul>
  </section>
</template>
