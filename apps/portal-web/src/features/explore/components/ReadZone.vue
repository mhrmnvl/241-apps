<script setup lang="ts">
import PantunBox from './PantunBox.vue'
import TermGlossary from './TermGlossary.vue'
import VerseCards from './VerseCards.vue'

const emit = defineEmits<{ earn: [stamp: string] }>()
</script>

<template>
  <section
    id="read"
    class="zone zone--read"
    aria-labelledby="read-heading"
  >
    <h2
      id="read-heading"
      class="landing-heading"
    >
      Ayat, pantun, dan istilah
    </h2>
    <VerseCards
      id="verses"
      @done="emit('earn', 'verses')"
    />
    <PantunBox
      id="pantun"
      @done="emit('earn', 'pantun')"
    />
    <TermGlossary
      id="glossary"
      @done="emit('earn', 'glossary')"
    />
  </section>
</template>
