<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { morseSignals, toMorse } from '../utils/morse'

const emit = defineEmits<{ done: [] }>()

const UNIT_MS = 200
const TONE_HZ = 600
const text = ref('PRAMUKA')
const isLit = ref(false)
const isSending = ref(false)
const code = computed(() => toMorse(text.value))
let timer: ReturnType<typeof setTimeout> | undefined
let audio: AudioContext | null = null
let volume: GainNode | null = null

function setSignal(isOn: boolean) {
  isLit.value = isOn
  if (audio && volume) {
    volume.gain.setTargetAtTime(isOn ? 0.15 : 0, audio.currentTime, 0.01)
  }
}

function stop() {
  clearTimeout(timer)
  isSending.value = false
  setSignal(false)
}

function openSound() {
  if (audio || typeof AudioContext === 'undefined') return
  audio = new AudioContext()
  volume = audio.createGain()
  volume.gain.value = 0
  const tone = audio.createOscillator()
  tone.frequency.value = TONE_HZ
  tone.connect(volume).connect(audio.destination)
  tone.start()
}

function send() {
  openSound()
  isSending.value = true
  const signals = morseSignals(code.value)
  const step = (index: number) => {
    const signal = signals[index]
    if (!signal) {
      stop()
      emit('done')
      return
    }
    setSignal(signal.isOn)
    timer = setTimeout(step, signal.units * UNIT_MS, index + 1)
  }
  step(0)
}

watch(text, stop)
onBeforeUnmount(() => {
  stop()
  void audio?.close()
})
</script>

<template>
  <ToolCard title="Kirim sandi Morse">
    <TextField
      v-model="text"
      label="Pesan"
      maxlength="20"
      autocomplete="off"
    />
    <div class="morse">
      <span
        class="morse-lamp"
        :class="{ 'morse-lamp--lit': isLit }"
      />
      <p class="morse-code">{{ code }}</p>
    </div>
    <Button
      type="button"
      :disabled="!code"
      @click="isSending ? stop() : send()"
    >
      {{ isSending ? 'Berhenti' : 'Kirim dengan lampu dan bunyi' }}
    </Button>
  </ToolCard>
</template>
