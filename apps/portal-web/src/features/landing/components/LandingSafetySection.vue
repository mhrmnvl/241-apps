<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { SAFETY_GUIDES } from '../data/schoolGuides'
import type { SchoolProfileSafetyGuides } from '../types'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ safetyGuides?: SchoolProfileSafetyGuides }>()

const activeId = ref<keyof SchoolProfileSafetyGuides>('victim')
const steps = computed(() => {
  const own = props.safetyGuides?.[activeId.value] ?? []
  return own.length
    ? own
    : SAFETY_GUIDES.find(({ id }) => id === activeId.value)?.steps
})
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
      class="marker-tabs sliding-row"
      role="group"
      aria-label="Kamu sebagai siapa"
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
      <RowHints />
    </div>
    <div class="safety-layout">
      <ol class="safety-steps arrow-room">
        <li
          v-for="(step, index) in steps"
          :key="index"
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
    <ChoiceArrow
      :choice="activeId"
      from=".marker-tab[aria-pressed='true']"
      to=".safety-steps li:first-child"
    />
  </section>
</template>
