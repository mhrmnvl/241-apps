<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { SAMPLE_MILESTONES } from '../data/sampleStructure'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const index = ref(0)
const active = computed(() => SAMPLE_MILESTONES[index.value])
</script>

<template>
  <section
    id="perjalanan"
    class="journey-section"
    aria-labelledby="journey-heading"
  >
    <LandingSectionHead
      id="journey-heading"
      title="Perjalanan madrasah"
      is-sample
    />
    <div class="journey-road">
      <button
        v-for="(milestone, place) in SAMPLE_MILESTONES"
        :key="milestone.id"
        type="button"
        class="journey-stop"
        :aria-current="place === index ? 'step' : undefined"
        @click="index = place"
      >
        <span class="journey-dot" />
        {{ milestone.year }}
      </button>
    </div>
    <div class="journey-summary">
      <div
        v-if="active"
        class="journey-story"
        role="status"
      >
        <h3 class="journey-title">{{ active.title }}</h3>
        <p>{{ active.text }}</p>
      </div>
      <HiddenLantern id="journey" />
      <Button
        type="button"
        @click="index = (index + 1) % SAMPLE_MILESTONES.length"
      >
        {{
          index + 1 < SAMPLE_MILESTONES.length ? 'Lanjut' : 'Ulangi dari awal'
        }}
      </Button>
    </div>
  </section>
</template>
