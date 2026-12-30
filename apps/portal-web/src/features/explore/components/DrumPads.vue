<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { onBeforeUnmount, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { DRUM_PATTERN, DRUM_SOUNDS, playDrum } from '../utils/drumSounds'

const emit = defineEmits<{ done: [] }>()

const HITS_FOR_STAMP = 8
const STEP_MS = 210
const lastHit = ref('')
const isPlaying = ref(false)
let hits = 0
let step = 0
let audio: AudioContext | null = null
let timer: ReturnType<typeof setInterval> | undefined

function hit(id: string) {
  const sound = DRUM_SOUNDS.find((item) => item.id === id)
  if (!sound || typeof AudioContext === 'undefined') return
  audio ??= new AudioContext()
  playDrum(audio, sound)
  lastHit.value = id
}

function tap(id: string) {
  hit(id)
  hits += 1
  if (hits === HITS_FOR_STAMP) emit('done')
}

function togglePattern() {
  isPlaying.value = !isPlaying.value
  clearInterval(timer)
  if (!isPlaying.value) return
  step = 0
  timer = setInterval(() => {
    hit(DRUM_PATTERN[step % DRUM_PATTERN.length] ?? '')
    step += 1
  }, STEP_MS)
}

onBeforeUnmount(() => {
  clearInterval(timer)
  void audio?.close()
})
</script>

<template>
  <ToolCard title="Tabuh hadrah">
    <p class="tool-lead">Ketuk rebananya, atau ikuti polanya.</p>
    <div class="drums">
      <button
        v-for="sound in DRUM_SOUNDS"
        :key="sound.id"
        type="button"
        class="drum"
        :class="{ 'drum--hit': sound.id === lastHit }"
        @click="tap(sound.id)"
      >
        {{ sound.label }}
      </button>
    </div>
    <Button
      type="button"
      :aria-pressed="isPlaying"
      @click="togglePattern"
    >
      {{ isPlaying ? 'Hentikan pola' : 'Putar pola' }}
    </Button>
  </ToolCard>
</template>
