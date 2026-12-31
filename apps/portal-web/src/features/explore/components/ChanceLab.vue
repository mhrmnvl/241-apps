<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { throwDice } from '../utils/throwDice'

const emit = defineEmits<{ done: [] }>()

const THROWS_FOR_STAMP = 100
const MOST_THROWS = 100_000
const counts = ref(throwDice(0))
const total = computed(() =>
  counts.value.reduce((sum, count) => sum + count, 0),
)
const highest = computed(() => Math.max(1, ...counts.value))

function roll(times: number) {
  const added = throwDice(times)
  counts.value = counts.value.map((count, side) => count + (added[side] ?? 0))
  if (total.value >= THROWS_FOR_STAMP) emit('done')
}

function share(count: number): string {
  return total.value ? `${formatNumber((count / total.value) * 100, 1)}%` : '0%'
}
</script>

<template>
  <ToolCard title="Dadu dan peluang">
    <p class="tool-lead">
      Makin sering dilempar, makin dekat tiap sisi ke 16,7%.
    </p>
    <ol
      class="dice"
      role="status"
    >
      <li
        v-for="(count, side) in counts"
        :key="side"
      >
        <span>{{ share(count) }}</span>
        <span
          class="dice-bar"
          :style="{ height: `${(count / highest) * 100}%` }"
        />
        <strong>{{ side + 1 }}</strong>
      </li>
    </ol>
    <p class="tool-note">{{ formatNumber(total) }} lemparan</p>
    <div class="tool-actions">
      <Button
        v-for="times in [1, 10, 100, 1000]"
        :key="times"
        variant="outline"
        type="button"
        :disabled="total + times > MOST_THROWS"
        @click="roll(times)"
      >
        {{ formatNumber(times) }} kali
      </Button>
      <Button
        variant="outline"
        type="button"
        :disabled="total === 0"
        @click="counts = throwDice(0)"
      >
        Ulangi
      </Button>
    </div>
  </ToolCard>
</template>
