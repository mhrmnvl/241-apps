<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { defineAsyncComponent } from 'vue'
import { RouterLink } from 'vue-router'
import LandingSectionHead from './LandingSectionHead.vue'

const QuizGame = defineAsyncComponent(() => import('./QuizGame.vue'))
const MemoryGame = defineAsyncComponent(() => import('./MemoryGame.vue'))
</script>

<template>
  <section
    id="bermain"
    class="play-section"
    aria-labelledby="play-heading"
  >
    <div class="play-introduction">
      <LandingSectionHead
        id="play-heading"
        title="Pojok bermain"
        lead="Istirahat sebentar. Jawab kuisnya atau cari pasangan kartunya."
      />
      <div class="play-lantern">
        <p class="play-hint">
          Ada lima lentera bersembunyi di situs ini. Sudah ketemu berapa?
        </p>
        <Button
          variant="link"
          as-child
          ><RouterLink to="/explore#passport">
            Lihat paspor jelajah
          </RouterLink></Button
        >
      </div>
    </div>
    <div class="play-layout">
      <QuizGame />
      <MemoryGame />
    </div>
  </section>
</template>
