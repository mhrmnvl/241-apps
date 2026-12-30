<script setup lang="ts">
import BranchingStory from './BranchingStory.vue'
import ChanceLab from './ChanceLab.vue'
import ClassPlant from './ClassPlant.vue'
import FlashcardDeck from './FlashcardDeck.vue'
import GroupMaker from './GroupMaker.vue'
import MorseSender from './MorseSender.vue'
import ReactionTest from './ReactionTest.vue'
import ScoreBoard from './ScoreBoard.vue'

const emit = defineEmits<{ earn: [stamp: string] }>()
</script>

<template>
  <section
    id="class"
    class="zone zone--class"
    aria-labelledby="class-heading"
  >
    <h2
      id="class-heading"
      class="landing-heading"
    >
      Dipakai bareng di kelas
    </h2>
    <div class="zone-pair">
      <GroupMaker
        id="groups"
        @done="emit('earn', 'groups')"
      />
      <ScoreBoard
        id="score"
        @done="emit('earn', 'score')"
      />
      <BranchingStory
        id="story"
        @done="emit('earn', 'story')"
      />
      <FlashcardDeck
        id="flash"
        @done="emit('earn', 'flash')"
      />
      <ChanceLab
        id="dice"
        @done="emit('earn', 'dice')"
      />
      <MorseSender
        id="morse"
        @done="emit('earn', 'morse')"
      />
      <ReactionTest
        id="reaction"
        @done="emit('earn', 'reaction')"
      />
      <ClassPlant
        id="plant"
        class="tool--wide plant-tool"
        @done="emit('earn', 'plant')"
      />
    </div>
  </section>
</template>
