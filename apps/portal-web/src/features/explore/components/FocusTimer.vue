<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, onBeforeUnmount, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import ToolCard from '@/shared/components/ToolCard.vue'

const emit = defineEmits<{ done: [] }>()

const LENGTHS = [10, 15, 25]
const minutes = ref(15)
const endsAt = ref<number | null>(null)
const now = ref(Date.now())
const finished = ref(0)
let timer: ReturnType<typeof setInterval> | undefined

const secondsLeft = computed(() =>
  endsAt.value === null
    ? minutes.value * 60
    : Math.max(0, Math.ceil((endsAt.value - now.value) / 1000)),
)
const clock = computed(
  () =>
    `${String(Math.floor(secondsLeft.value / 60)).padStart(2, '0')}.${String(secondsLeft.value % 60).padStart(2, '0')}`,
)

function stop() {
  clearInterval(timer)
  endsAt.value = null
}

function tick() {
  now.value = Date.now()
  if (secondsLeft.value > 0) return
  finished.value += 1
  stop()
  emit('done')
}

function start() {
  now.value = Date.now()
  endsAt.value = now.value + minutes.value * 60_000
  timer = setInterval(tick, 500)
}

onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <ToolCard title="Waktu fokus">
    <p class="tool-lead">
      Simpan ponselmu, belajar sampai angkanya habis, lalu istirahat.
    </p>
    <div class="explorer-tabs sliding-row">
      <Button
        v-for="length in LENGTHS"
        :key="length"
        :variant="length === minutes ? 'default' : 'outline'"
        type="button"
        :aria-pressed="length === minutes"
        :disabled="endsAt !== null"
        @click="minutes = length"
      >
        {{ length }} menit
      </Button>
      <RowHints />
    </div>
    <p
      class="focus-clock arrow-room"
      role="timer"
    >
      {{ clock }}
    </p>
    <Button
      type="button"
      @click="endsAt === null ? start() : stop()"
    >
      {{ endsAt === null ? 'Mulai fokus' : 'Berhenti' }}
    </Button>
    <p
      class="tool-note"
      role="status"
    >
      <template v-if="finished > 0">
        {{ finished }} kali selesai. Berdiri dulu, minum air.
      </template>
    </p>
    <ChoiceArrow
      :choice="minutes"
      from="[aria-pressed='true']"
      to=".focus-clock"
    />
  </ToolCard>
</template>
