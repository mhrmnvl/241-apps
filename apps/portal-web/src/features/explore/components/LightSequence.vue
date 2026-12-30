<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, onBeforeUnmount, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'

const emit = defineEmits<{ done: [] }>()

const LAMPS = ['Biru', 'Kuning', 'Hijau', 'Jingga']
const LENGTH_FOR_STAMP = 5
const STEP_MS = 650

const order = ref<number[]>([])
const lit = ref(-1)
const answered = ref(0)
const phase = ref<'idle' | 'watch' | 'repeat' | 'lost'>('idle')
const best = ref(0)
let timer: ReturnType<typeof setTimeout> | undefined

const message = computed(() => {
  if (phase.value === 'watch') return 'Perhatikan urutannya.'
  if (phase.value === 'repeat') return 'Giliranmu. Ulangi urutannya.'
  if (phase.value === 'lost') {
    return `Keliru di urutan ${order.value.length}. Terpanjang ${best.value}.`
  }
  return 'Lampu menyala bergantian. Ingat urutannya, lalu ulangi.'
})

function show(step: number) {
  const lamp = order.value[Math.floor(step / 2)]
  if (lamp === undefined) {
    phase.value = 'repeat'
    return
  }
  lit.value = step % 2 === 0 ? lamp : -1
  timer = setTimeout(show, step % 2 === 0 ? STEP_MS : STEP_MS / 3, step + 1)
}

function grow() {
  order.value = [...order.value, Math.floor(Math.random() * LAMPS.length)]
  answered.value = 0
  phase.value = 'watch'
  timer = setTimeout(show, STEP_MS, 0)
}

function start() {
  clearTimeout(timer)
  order.value = []
  grow()
}

function press(lamp: number) {
  if (phase.value !== 'repeat') return
  if (lamp !== order.value[answered.value]) {
    phase.value = 'lost'
    return
  }
  answered.value += 1
  if (answered.value < order.value.length) return
  best.value = Math.max(best.value, order.value.length)
  if (order.value.length === LENGTH_FOR_STAMP) emit('done')
  grow()
}

onBeforeUnmount(() => clearTimeout(timer))
</script>

<template>
  <ToolCard title="Ingat lampunya">
    <p
      class="tool-lead"
      role="status"
    >
      {{ message }}
    </p>
    <div class="lamps">
      <button
        v-for="(lamp, index) in LAMPS"
        :key="lamp"
        type="button"
        class="lamp"
        :class="[`lamp--${index}`, { 'lamp--lit': index === lit }]"
        :aria-label="index === lit ? `${lamp} menyala` : lamp"
        :aria-disabled="phase !== 'repeat'"
        @click="press(index)"
      />
    </div>
    <span
      class="sr-only"
      aria-live="assertive"
      >{{ LAMPS[lit] ?? '' }}</span
    >
    <Button
      type="button"
      @click="start"
    >
      {{ phase === 'idle' ? 'Mulai' : 'Mulai dari awal' }}
    </Button>
  </ToolCard>
</template>
