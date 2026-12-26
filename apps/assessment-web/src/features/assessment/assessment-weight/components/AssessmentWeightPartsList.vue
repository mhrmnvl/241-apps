<script setup lang="ts">
import { CheckCircle2, RotateCcw } from '@lucide/vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  WEIGHT_PARTS,
  WEIGHT_PART_LABELS,
  type PartWeights,
  type WeightPart,
} from '../types'

defineProps<{
  weights: PartWeights
  total: number
  isBalanced: boolean
  remaining: number
}>()

const emit = defineEmits<{
  applyDefault: []
  updateWeight: [part: WeightPart, value: number]
}>()

const PART_COLORS: Record<WeightPart, string> = {
  SUMMATIVE: 'bg-info',
  FINAL: 'bg-destructive',
}
const PART_VARIANTS: Record<WeightPart, 'info' | 'destructive'> = {
  SUMMATIVE: 'info',
  FINAL: 'destructive',
}
</script>

<template>
  <div class="flex flex-col justify-between gap-3 rounded-lg border p-3">
    <div class="space-y-2">
      <div
        class="flex min-h-[var(--control-h-md,2rem)] items-center justify-between"
      >
        <span class="text-control font-medium text-muted-foreground">
          Distribusi Bobot
        </span>
        <Button
          type="button"
          variant="ghost"
          class="text-muted-foreground"
          @click="emit('applyDefault')"
        >
          <RotateCcw class="size-4" />
          Isi Standar
        </Button>
      </div>
      <div
        v-for="part in WEIGHT_PARTS"
        :key="part"
        class="flex items-center gap-2"
      >
        <Badge
          :variant="PART_VARIANTS[part]"
          class="w-20 justify-start shrink-0"
        >
          {{ WEIGHT_PART_LABELS[part] }}
        </Badge>
        <div class="flex-1 h-1.5 rounded-full bg-muted/50 overflow-hidden">
          <div
            class="h-full rounded-full transition-all duration-300 ease-out"
            :class="PART_COLORS[part]"
            :style="{ width: `${weights[part]}%` }"
          />
        </div>
        <FloatingField
          v-slot="{ value, handleChange }"
          :name="part"
          :label="WEIGHT_PART_LABELS[part]"
          hide-label
          class="w-16 shrink-0 pt-0"
        >
          <FormControl>
            <FormattedNumberInput
              :model-value="Number(value ?? 0)"
              numeric
              suffix="%"
              :max-digits="3"
              class="text-right"
              @update:model-value="
                (next) => {
                  const numeric =
                    next === undefined
                      ? 0
                      : Math.min(Math.max(Number(next), 0), 100)
                  handleChange(numeric)
                  emit('updateWeight', part, numeric)
                }
              "
            />
          </FormControl>
        </FloatingField>
      </div>
    </div>

    <div
      class="flex items-center justify-between border-t pt-2 text-control transition-colors"
      :class="
        isBalanced
          ? 'text-success'
          : total > 100
            ? 'text-destructive'
            : 'text-foreground'
      "
    >
      <div class="flex items-center gap-1.5">
        <CheckCircle2
          v-if="isBalanced"
          class="size-4 text-success"
        />
        <span class="font-medium">Total</span>
      </div>
      <span class="font-semibold">
        {{ total }}%
        <span
          v-if="!isBalanced"
          class="font-normal ml-1"
          :class="total > 100 ? 'text-destructive/80' : 'text-muted-foreground'"
        >
          ({{ remaining > 0 ? `kurang ${remaining}` : `lebih ${-remaining}` }})
        </span>
      </span>
    </div>
  </div>
</template>
