<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { GAMES_URL } from '@/features/landing'
import CapitalQuiz from './CapitalQuiz.vue'
import DrumPads from './DrumPads.vue'
import LetterPuzzle from './LetterPuzzle.vue'
import LightSequence from './LightSequence.vue'
import MathSprint from './MathSprint.vue'
import MazeWalk from './MazeWalk.vue'
import PicturePuzzle from './PicturePuzzle.vue'
import ThreeInRow from './ThreeInRow.vue'
import TypingRace from './TypingRace.vue'
import WordCards from './WordCards.vue'

const emit = defineEmits<{ earn: [stamp: string] }>()
</script>

<template>
  <section
    id="games"
    class="zone zone--play"
    aria-labelledby="games-heading"
  >
    <h2
      id="games-heading"
      class="landing-heading"
    >
      Sepuluh permainan untuk istirahat
    </h2>
    <div class="zone-pair">
      <MathSprint
        id="math"
        @done="emit('earn', 'math')"
      />
      <PicturePuzzle
        id="puzzle"
        @done="emit('earn', 'puzzle')"
      />
      <LetterPuzzle
        id="letters"
        @done="emit('earn', 'letters')"
      />
      <ThreeInRow
        id="row"
        @done="emit('earn', 'row')"
      />
      <DrumPads
        id="drums"
        @done="emit('earn', 'drums')"
      />
      <CapitalQuiz
        id="capital"
        @done="emit('earn', 'capital')"
      />
      <LightSequence
        id="lights"
        @done="emit('earn', 'lights')"
      />
      <MazeWalk
        id="maze"
        @done="emit('earn', 'maze')"
      />
      <TypingRace
        id="typing"
        @done="emit('earn', 'typing')"
      />
      <WordCards
        id="words"
        @done="emit('earn', 'words')"
      />
    </div>
    <Button
      as="a"
      variant="link"
      :href="GAMES_URL"
    >
      Main bareng sekelas di 241 Games
    </Button>
  </section>
</template>
