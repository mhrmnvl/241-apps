<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { formatWeekday } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { SAMPLE_UNIFORMS } from '../data/sampleSchoolLife'
import { revealTab } from '../utils/revealTab'
import LandingSectionHead from './LandingSectionHead.vue'
import clothes from '../assets/coretan-uniform-clothes.svg?no-inline'

const today = formatWeekday(new Date())
const activeDay = ref(
  SAMPLE_UNIFORMS.find(({ day }) => day === today)?.day ?? 'Senin',
)
const uniform = computed(() =>
  SAMPLE_UNIFORMS.find(({ day }) => day === activeDay.value),
)
const colorNotes = computed(() => {
  const names = uniform.value?.name.split(' dan ') ?? []
  return names.length === 2 ? names : []
})
</script>

<template>
  <section
    id="seragam"
    class="uniform-section"
    aria-labelledby="uniform-heading"
  >
    <div class="uniform-copy">
      <LandingSectionHead
        id="uniform-heading"
        title="Hari ini pakai seragam apa?"
        lead="Pilih harinya, bajunya ikut berganti."
        is-sample
      />
      <div
        class="marker-tabs"
        role="group"
        aria-label="Hari"
        @click="revealTab"
        @focusin="revealTab"
      >
        <Button
          v-for="{ day } in SAMPLE_UNIFORMS"
          :key="day"
          class="marker-tab"
          variant="ghost"
          type="button"
          :aria-pressed="activeDay === day"
          @click="activeDay = day"
        >
          {{ day }}
        </Button>
      </div>
    </div>
    <div
      v-if="uniform"
      class="uniform-display"
    >
      <div class="uniform-drawing">
        <svg
          class="uniform-figure"
          viewBox="0 0 1440 556"
          role="img"
          :aria-label="`Seragam ${uniform.name}`"
          :style="{
            '--uniform-shirt': uniform.top,
            '--uniform-bottom': uniform.bottom,
            '--uniform-scarf': uniform.scarf,
          }"
        >
          <use :href="`${clothes}#clothes`" />
          <g
            v-if="colorNotes.length"
            class="uniform-notes"
          >
            <use :href="`${clothes}#arrows`" />
            <text
              x="200"
              y="306"
              transform="rotate(-4 200 306)"
            >
              {{ colorNotes[0] }}
            </text>
            <text
              x="190"
              y="488"
              transform="rotate(-4 190 488)"
            >
              {{ colorNotes[1] }}
            </text>
          </g>
        </svg>
      </div>
      <div
        class="uniform-answer"
        role="status"
      >
        <p class="uniform-name">
          {{ uniform.name }}
        </p>
        <p class="uniform-text">{{ uniform.text }}</p>
        <p
          v-if="activeDay === today"
          class="uniform-text"
        >
          Ini seragam untuk hari ini.
        </p>
      </div>
    </div>
  </section>
</template>
