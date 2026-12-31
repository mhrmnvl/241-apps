<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import { SAMPLE_MILESTONES } from '../data/sampleStructure'
import type { SchoolProfileMilestone } from '../types'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const props = withDefaults(
  defineProps<{ milestones?: SchoolProfileMilestone[] }>(),
  { milestones: () => [] },
)

const stops = computed(() =>
  props.milestones.length ? props.milestones : SAMPLE_MILESTONES,
)
const chosen = ref(0)
const index = computed(() => Math.min(chosen.value, stops.value.length - 1))
const active = computed(() => stops.value[index.value])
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
      :is-sample="milestones.length === 0"
    />
    <div
      class="journey-road"
      :data-stops="stops.length"
      :style="{ '--stops': stops.length }"
    >
      <button
        v-for="(milestone, place) in stops"
        :key="place"
        type="button"
        class="journey-stop"
        :aria-current="place === index ? 'step' : undefined"
        @click="chosen = place"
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
        <h3 class="journey-title arrow-room">{{ active.title }}</h3>
        <p>{{ active.text }}</p>
      </div>
      <HiddenLantern id="journey" />
      <Button
        v-if="stops.length > 1"
        type="button"
        @click="chosen = (index + 1) % stops.length"
      >
        {{ index + 1 < stops.length ? 'Lanjut' : 'Ulangi dari awal' }}
      </Button>
    </div>
    <ChoiceArrow
      :choice="index"
      from=".journey-stop[aria-current='step']"
      to=".journey-title"
    />
  </section>
</template>
