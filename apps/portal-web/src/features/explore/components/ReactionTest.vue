<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'

const emit = defineEmits<{ done: [] }>()

const SHORTEST_WAIT_MS = 1500
const EXTRA_WAIT_MS = 2500
const TRIES_FOR_STAMP = 3
const phase = ref<'idle' | 'wait' | 'go' | 'early'>('idle')
const times = ref<number[]>([])
let shownAt = 0
let timer: ReturnType<typeof setTimeout> | undefined

const label = computed(() => {
  if (phase.value === 'wait') return 'Tunggu kuning...'
  if (phase.value === 'go') return 'Sekarang!'
  if (phase.value === 'early') return 'Terlalu cepat. Coba lagi'
  const last = times.value.at(-1)
  return last === undefined ? 'Mulai' : `${last} milidetik. Lagi?`
})

function start() {
  phase.value = 'wait'
  timer = setTimeout(
    () => {
      phase.value = 'go'
      shownAt = performance.now()
    },
    SHORTEST_WAIT_MS + Math.random() * EXTRA_WAIT_MS,
  )
}

function press() {
  if (phase.value === 'wait') {
    clearTimeout(timer)
    phase.value = 'early'
    return
  }
  if (phase.value !== 'go') {
    start()
    return
  }
  times.value.push(Math.round(performance.now() - shownAt))
  phase.value = 'idle'
  if (times.value.length === TRIES_FOR_STAMP) emit('done')
}

onBeforeUnmount(() => clearTimeout(timer))
</script>

<template>
  <ToolCard title="Secepat apa tanganmu?">
    <p class="tool-lead">Sentuh kotaknya begitu warnanya menjadi kuning.</p>
    <button
      type="button"
      class="reaction"
      :class="`reaction--${phase}`"
      @click="press"
    >
      <span aria-live="assertive">{{ label }}</span>
    </button>
    <p class="tool-note">
      {{
        times.length
          ? `Tercepat ${Math.min(...times)} milidetik dari ${times.length} kali.`
          : ''
      }}
    </p>
  </ToolCard>
</template>
