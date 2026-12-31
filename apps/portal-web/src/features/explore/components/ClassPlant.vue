<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { readSavedList, saveList } from '@/shared/utils/savedList'

const emit = defineEmits<{ done: [] }>()

const STORAGE_KEY = 'portal-plant'
const FULL_GROWN = 7
const DAYS_FOR_STAMP = 3
const GROUND = 150
const STEP = 15
const today = todayWib()
const days = ref(readSavedList(STORAGE_KEY).slice(0, FULL_GROWN))
const isWatered = computed(() => days.value.includes(today))
const isGrown = computed(() => days.value.length >= FULL_GROWN)
const top = computed(() => GROUND - 8 - days.value.length * STEP)

const message = computed(() => {
  if (isGrown.value) return 'Sudah berbunga! Tanam benih baru kapan saja.'
  if (isWatered.value) return 'Sudah disiram hari ini. Kembali lagi besok.'
  return 'Siram sekali sehari. Kalau lupa, tanamannya menunggu.'
})

function water() {
  days.value = isGrown.value ? [] : [...days.value, today]
  saveList(STORAGE_KEY, days.value)
  if (days.value.length === DAYS_FOR_STAMP) emit('done')
}
</script>

<template>
  <ToolCard title="Tanaman kelas">
    <svg
      viewBox="0 0 200 200"
      class="plant"
      role="img"
      :aria-label="`Tanaman sudah disiram ${days.length} dari ${FULL_GROWN} hari`"
    >
      <path
        :d="`M100 ${GROUND}V${top}`"
        class="plant-stem"
      />
      <path
        v-for="leaf in days.length"
        :key="leaf"
        :d="
          leaf % 2 === 0
            ? `M100 ${GROUND - leaf * STEP}q22 -20 40 -8q-14 18 -40 8Z`
            : `M100 ${GROUND - leaf * STEP}q-22 -20 -40 -8q14 18 40 8Z`
        "
        class="plant-leaf"
      />
      <g v-if="isGrown">
        <circle
          v-for="petal in 8"
          :key="petal"
          cx="100"
          :cy="top - 15"
          r="8"
          :transform="`rotate(${petal * 45} 100 ${top})`"
          class="plant-petal"
        />
        <circle
          cx="100"
          :cy="top"
          r="9"
          class="plant-heart"
        />
      </g>
      <path
        d="M62 150H138L129 194H71Z"
        class="plant-pot"
      />
    </svg>
    <p role="status">{{ message }}</p>
    <Button
      type="button"
      :disabled="isWatered && !isGrown"
      @click="water"
    >
      {{ isGrown ? 'Tanam benih baru' : 'Siram' }}
    </Button>
  </ToolCard>
</template>
