<script setup lang="ts">
import { computed } from 'vue'
import {
  WEIGHT_PARTS,
  WEIGHT_PART_LABELS,
  type PartWeights,
  type WeightPart,
} from '../types'

const props = defineProps<{
  weights: PartWeights
  isBalanced: boolean
}>()

const SAMPLE_SCORES: Record<WeightPart, number> = {
  SUMATIF: 83,
  FINAL: 87,
}

const usedParts = computed(() =>
  WEIGHT_PARTS.filter((part) => props.weights[part] > 0),
)

const sampleResult = computed(() => {
  if (!props.isBalanced || usedParts.value.length === 0) return null
  const sum = usedParts.value.reduce(
    (acc, part) => acc + SAMPLE_SCORES[part] * props.weights[part],
    0,
  )
  return Math.floor(Number((sum / 100).toFixed(6)) + 0.5)
})
</script>

<template>
  <div class="rounded-md border bg-muted/30 p-3 text-control space-y-2">
    <span class="block font-medium">Simulasi Nilai</span>
    <template v-if="sampleResult">
      <div class="space-y-1">
        <div
          v-for="part in usedParts"
          :key="part"
          class="flex items-center justify-between text-muted-foreground"
        >
          <span>{{ WEIGHT_PART_LABELS[part] }}</span>
          <span>
            {{ SAMPLE_SCORES[part] }} × {{ weights[part] }}% =
            <span class="text-foreground font-medium">
              {{ ((SAMPLE_SCORES[part] * weights[part]) / 100).toFixed(1) }}
            </span>
          </span>
        </div>
      </div>
      <div class="border-t pt-2 flex items-center justify-between">
        <span class="font-medium">Nilai Akhir (dibulatkan)</span>
        <span class="font-semibold">{{ sampleResult }}</span>
      </div>
    </template>
    <p
      v-else
      class="text-muted-foreground"
    >
      Atur total bobot hingga tepat 100% untuk melihat simulasi nilai akhir.
    </p>
  </div>
</template>
