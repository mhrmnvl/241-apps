<script setup lang="ts">
import ArabicNumbers from './ArabicNumbers.vue'
import AtomCards from './AtomCards.vue'
import ShapeLab from './ShapeLab.vue'
import UnitConverter from './UnitConverter.vue'

const emit = defineEmits<{ earn: [stamp: string] }>()
</script>

<template>
  <section
    id="learn"
    class="zone zone--learn"
    aria-labelledby="learn-heading"
  >
    <h2
      id="learn-heading"
      class="landing-heading"
    >
      Coba, ukur, lalu pahami
    </h2>
    <div class="zone-pair">
      <ShapeLab
        id="shape"
        class="tool--tall"
        @done="emit('earn', 'shape')"
      />
      <UnitConverter
        id="unit"
        @done="emit('earn', 'unit')"
      />
      <ArabicNumbers
        id="digits"
        @done="emit('earn', 'digits')"
      />
      <AtomCards
        id="atom"
        @done="emit('earn', 'atom')"
      />
    </div>
  </section>
</template>
