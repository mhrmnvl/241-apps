<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import RangeField from '@/shared/components/RangeField.vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { neededScore, readScores } from '../utils/gradeAverage'

const emit = defineEmits<{ done: [] }>()

const text = ref('')
const target = ref(85)
const scores = computed(() => readScores(text.value))
const average = computed(
  () =>
    scores.value.reduce((sum, score) => sum + score, 0) / scores.value.length,
)
const advice = computed(() => {
  const needed = neededScore(scores.value, target.value)
  if (needed > 100) {
    return 'Belum terkejar dengan satu ulangan. Naikkan pelan-pelan.'
  }
  if (needed <= 0) return 'Rata-ratamu aman, berapa pun nilai berikutnya.'
  return `Ulangan berikutnya perlu paling sedikit ${needed}.`
})
</script>

<template>
  <ToolCard title="Kejar nilai">
    <TextField
      v-model="text"
      label="Nilai ulanganmu"
      inputmode="numeric"
      autocomplete="off"
      placeholder="80, 75, 90"
      @change="scores.length > 0 && emit('done')"
    />
    <RangeField
      v-model="target"
      :label="`Target rata-rata ${target}`"
      :min="60"
      :max="100"
    />
    <div role="status">
      <p
        v-if="scores.length === 0"
        class="tool-lead"
      >
        Tulis nilainya, pisahkan dengan koma.
      </p>
      <template v-else>
        <p class="plan-result">
          Rata-rata {{ formatNumber(Math.round(average * 10) / 10) }}
        </p>
        <p class="tool-lead">{{ advice }}</p>
      </template>
    </div>
  </ToolCard>
</template>
