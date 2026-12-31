<script setup lang="ts">
import CardMaker from './CardMaker.vue'
import DrawingBoard from './DrawingBoard.vue'
import GateColoring from './GateColoring.vue'
import PatternMaker from './PatternMaker.vue'
import TimeCapsule from './TimeCapsule.vue'

defineProps<{ isFull: boolean }>()
const emit = defineEmits<{ earn: [stamp: string] }>()
</script>

<template>
  <section
    id="make"
    class="zone zone--make"
    aria-labelledby="make-heading"
  >
    <h2
      id="make-heading"
      class="landing-heading"
    >
      Karya buatanmu sendiri
    </h2>
    <PatternMaker
      id="pattern"
      @done="emit('earn', 'pattern')"
    />
    <GateColoring
      id="coloring"
      @done="emit('earn', 'coloring')"
    />
    <DrawingBoard
      id="drawing"
      @done="emit('earn', 'drawing')"
    />
    <TimeCapsule
      id="letter"
      @done="emit('earn', 'letter')"
    />
    <CardMaker
      id="card"
      :has-badge="isFull"
      @done="emit('earn', 'card')"
    />
  </section>
</template>
