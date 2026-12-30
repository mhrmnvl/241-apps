<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, onBeforeUnmount, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'

const emit = defineEmits<{ done: [] }>()

const PHASES = [
  { id: 'in', label: 'Tarik napas', seconds: 4 },
  { id: 'hold', label: 'Tahan', seconds: 4 },
  { id: 'out', label: 'Embuskan', seconds: 6 },
]
const ROUNDS = 3

const step = ref(-1)
let timer: ReturnType<typeof setTimeout> | undefined

const phase = computed(() => PHASES[step.value % PHASES.length])
const round = computed(() => Math.floor(step.value / PHASES.length) + 1)

function stop() {
  clearTimeout(timer)
  step.value = -1
}

function advance() {
  step.value += 1
  if (step.value === ROUNDS * PHASES.length) {
    stop()
    emit('done')
    return
  }
  timer = setTimeout(advance, (phase.value?.seconds ?? 0) * 1000)
}

onBeforeUnmount(() => clearTimeout(timer))
</script>

<template>
  <ToolCard title="Tenang dulu">
    <p class="tool-lead">
      Gugup sebelum ulangan? Ikuti lingkarannya tiga kali.
    </p>
    <div class="breath">
      <span
        class="breath-circle"
        :class="step >= 0 && phase ? `breath-circle--${phase.id}` : ''"
        :style="{ transitionDuration: `${phase?.seconds ?? 1}s` }"
      />
      <p
        class="breath-text"
        role="status"
      >
        {{ step < 0 ? 'Siap?' : phase?.label }}
      </p>
    </div>
    <Button
      type="button"
      @click="step < 0 ? advance() : stop()"
    >
      {{ step < 0 ? 'Mulai' : `Berhenti, putaran ${round} dari ${ROUNDS}` }}
    </Button>
  </ToolCard>
</template>
