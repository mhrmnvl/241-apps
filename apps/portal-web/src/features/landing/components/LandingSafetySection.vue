<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { SAFETY_GUIDES } from '../data/schoolGuides'
import { revealTab } from '../utils/revealTab'
import LandingSectionHead from './LandingSectionHead.vue'

const activeId = ref('victim')
const active = computed(() =>
  SAFETY_GUIDES.find(({ id }) => id === activeId.value),
)
</script>

<template>
  <section
    id="aman"
    class="safety-section"
    aria-labelledby="safety-heading"
  >
    <LandingSectionHead
      id="safety-heading"
      title="Kalau ada yang menyakitimu, bicaralah"
      lead="Perundungan tidak boleh dibiarkan. Mulai dari sini."
    />
    <div
      class="marker-tabs"
      role="group"
      aria-label="Kamu sebagai siapa"
      @click="revealTab"
      @focusin="revealTab"
    >
      <Button
        v-for="guide in SAFETY_GUIDES"
        :key="guide.id"
        class="marker-tab"
        variant="ghost"
        type="button"
        :aria-pressed="guide.id === activeId"
        @click="activeId = guide.id"
      >
        {{ guide.label }}
      </Button>
    </div>
    <div class="safety-layout">
      <ol
        v-if="active"
        class="safety-steps"
      >
        <li
          v-for="step in active.steps"
          :key="step"
        >
          {{ step }}
        </li>
      </ol>
      <div class="safety-help marker-panel marker-panel--navy">
        <p class="safety-number">129</p>
        <p>
          SAPA 129, layanan Kementerian Pemberdayaan Perempuan dan Perlindungan
          Anak untuk melaporkan kekerasan.
        </p>
        <div class="ask-actions">
          <Button
            as="a"
            href="tel:129"
          >
            Telepon 129
          </Button>
          <Button
            as="a"
            variant="link"
            href="https://wa.me/628111129129"
            target="_blank"
            rel="noopener noreferrer"
          >
            Lewat WhatsApp
          </Button>
        </div>
      </div>
    </div>
  </section>
</template>
