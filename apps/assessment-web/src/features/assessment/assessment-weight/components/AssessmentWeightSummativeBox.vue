<script setup lang="ts">
import { ASSESSMENT_TYPE_LABELS } from '@/features/assessment/assessment-item/constants/category'
import { computed } from 'vue'
import { CheckCircle2 } from '@lucide/vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import {
  SUMMATIVE_TYPES,
  type SummativeShares,
  type SummativeType,
} from '../types'

const props = defineProps<{
  shares: SummativeShares
  sharesTotal: number
  sharesValid: boolean
}>()

const emit = defineEmits<{
  update: [type: SummativeType, value: string | number | null | undefined]
}>()

const remaining = computed(() => 100 - props.sharesTotal)
</script>

<template>
  <div class="flex flex-col justify-between gap-3 rounded-lg border p-3">
    <div class="space-y-2">
      <div
        class="flex min-h-[var(--control-h-md,2rem)] items-center justify-between"
      >
        <span class="text-control font-medium text-muted-foreground">
          Rincian Sumatif
        </span>
      </div>
      <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <label
          v-for="type in SUMMATIVE_TYPES"
          :key="type"
          class="flex items-center justify-between gap-2 text-control"
        >
          <span class="shrink-0">{{ ASSESSMENT_TYPE_LABELS[type] }}</span>
          <FormattedNumberInput
            :model-value="shares[type]"
            :aria-label="`Bagian ${ASSESSMENT_TYPE_LABELS[type]} dalam Sumatif`"
            numeric
            suffix="%"
            :max-digits="3"
            class="w-16 shrink-0 text-right"
            @update:model-value="(next) => emit('update', type, next)"
          />
        </label>
      </div>
    </div>

    <div
      class="flex items-center justify-between border-t pt-2 text-control transition-colors"
      :class="
        sharesTotal === 100
          ? 'text-success'
          : !sharesValid
            ? 'text-destructive'
            : 'text-muted-foreground'
      "
    >
      <div class="flex items-center gap-1.5">
        <CheckCircle2
          v-if="sharesTotal === 100"
          class="size-4 text-success"
        />
        <span class="font-medium">Total</span>
      </div>
      <span
        v-if="sharesTotal === 0"
        class="font-medium"
      >
        Otomatis (rata-rata)
      </span>
      <span
        v-else
        class="font-semibold"
      >
        {{ sharesTotal }}%
        <span
          v-if="!sharesValid"
          class="ml-1 font-normal"
          :class="
            sharesTotal > 100 ? 'text-destructive/80' : 'text-muted-foreground'
          "
        >
          ({{ remaining > 0 ? `kurang ${remaining}` : `lebih ${-remaining}` }})
        </span>
      </span>
    </div>
  </div>
</template>
