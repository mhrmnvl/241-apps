<script setup lang="ts">
import innerGate from '../assets/gate-inner.svg'
import middleGate from '../assets/gate-middle.svg'
import outerGate from '../assets/gate-outer.svg'
import { PILLAR_TEXTS } from '../data/schoolPageTexts'
import type { SchoolProfileTitledText } from '../types'

defineProps<{ pillars?: SchoolProfileTitledText[] }>()

const GATES = [outerGate, middleGate, innerGate]
</script>

<template>
  <section
    id="pilar"
    class="pillars-section"
    aria-labelledby="pillars-heading"
  >
    <h2
      id="pillars-heading"
      class="landing-heading"
    >
      Tiga gerbang pembentuk karakter
    </h2>
    <ul class="pillars-row">
      <li
        v-for="(gate, index) in pillars?.length ? pillars : PILLAR_TEXTS"
        :key="gate.title"
        class="pillar"
      >
        <img
          :src="GATES[index]"
          alt=""
          width="216"
          height="254"
          loading="lazy"
          class="pillar-image"
        />
        <h3 class="pillar-title">{{ gate.title }}</h3>
        <p class="pillar-text">{{ gate.text }}</p>
      </li>
    </ul>
  </section>
</template>
