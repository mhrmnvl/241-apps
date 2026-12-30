<script setup lang="ts">
import calligraphy from '../assets/coretan-calligraphy.svg'
import story from '../assets/coretan-short-story.svg'
import experiment from '../assets/coretan-science-project.svg'
import drawing from '../assets/coretan-drawing.svg'
import review from '../assets/coretan-book-review.svg'
import { computed, ref } from 'vue'
import { SAMPLE_WORKS } from '../data/sampleWorks'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const drawings = [null, calligraphy, story, experiment, drawing, review]
const openId = ref('poem')
const open = computed(() => SAMPLE_WORKS.find(({ id }) => id === openId.value))
</script>

<template>
  <section
    id="karya"
    class="works-section"
    aria-labelledby="works-heading"
  >
    <LandingSectionHead
      id="works-heading"
      title="Mading siswa"
      lead="Ambil satu kertas dari papan untuk membacanya."
      is-sample
    />
    <div class="works-layout">
      <div class="works-board marker-frame">
        <button
          v-for="(work, index) in SAMPLE_WORKS"
          :key="work.id"
          type="button"
          class="work-note"
          :aria-pressed="work.id === openId"
          @click="openId = work.id"
        >
          <img
            v-if="drawings[index] && work.id !== openId"
            :src="drawings[index]"
            alt=""
            width="100"
            height="62"
          />
          {{ work.kind }}
        </button>
      </div>
      <article
        v-if="open"
        class="work-paper marker-panel marker-panel--white marker-frame"
        role="status"
      >
        <p class="work-kind">{{ open.kind }}</p>
        <h3 class="work-title">{{ open.title }}</h3>
        <p>{{ open.text }}</p>
        <p class="work-author">Nama siswa, kelas</p>
      </article>
      <HiddenLantern id="works" />
    </div>
  </section>
</template>
