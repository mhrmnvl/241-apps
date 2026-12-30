<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Progress } from '@mts241alikhlash/ui/progress'
import {
  formatDate,
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import RangeField from '@/shared/components/RangeField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { shiftDay } from '@/shared/utils/dayMath'
import { weeksToGoal } from '../utils/savingsPlan'

const emit = defineEmits<{ done: [] }>()

const goal = ref(250_000)
const saved = ref(0)
const weekly = ref(15_000)

const weeks = computed(() =>
  weeksToGoal(goal.value || 0, saved.value || 0, weekly.value || 0),
)
const progress = computed(() =>
  goal.value > 0 ? Math.min(100, ((saved.value || 0) / goal.value) * 100) : 0,
)
const goalDay = computed(() => shiftDay(todayWib(), (weeks.value ?? 0) * 7))
</script>

<template>
  <ToolCard title="Celengan">
    <Progress
      :model-value="progress"
      class="h-4"
      aria-label="Tabungan yang sudah terkumpul"
    />
    <FloatingLabelField
      label="Harga yang kamu incar"
      for="savings-goal"
      :floating="goal > 0"
      class="w-full"
    >
      <FormattedNumberInput
        id="savings-goal"
        v-model="goal"
        prefix="Rp "
        thousands
        numeric
        :max-digits="9"
        @change="emit('done')"
      />
    </FloatingLabelField>
    <FloatingLabelField
      label="Sudah terkumpul"
      for="savings-saved"
      :floating="saved > 0"
      class="w-full"
    >
      <FormattedNumberInput
        id="savings-saved"
        v-model="saved"
        prefix="Rp "
        thousands
        numeric
        :max-digits="9"
      />
    </FloatingLabelField>
    <RangeField
      v-model="weekly"
      :label="`Sisihkan tiap pekan: ${formatRupiah(weekly)}`"
      :min="1000"
      :max="100000"
      :step="1000"
    />
    <div role="status">
      <p class="plan-result">
        {{ weeks === 0 ? 'Sudah cukup!' : `${weeks} pekan lagi` }}
      </p>
      <p
        v-if="weeks && weeks < 1000"
        class="tool-lead"
      >
        Kira-kira {{ formatDate(goalDay, 'long') }}.
      </p>
    </div>
  </ToolCard>
</template>
