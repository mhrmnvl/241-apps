<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { formatDate, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import RangeField from '@/shared/components/RangeField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { shiftDay } from '@/shared/utils/dayMath'
import { JUZ_30 } from '../data/shortSurahs'
import { splitVerses, type VerseRange } from '../utils/memorizationPlan'

const emit = defineEmits<{ done: [] }>()

const PREVIEW_DAYS = 7
const START_POINTS = [
  { label: 'Dari An-Nas', surahs: [...JUZ_30].reverse() },
  { label: "Dari An-Naba'", surahs: JUZ_30 },
]

const perDay = ref(5)
const startLabel = ref(START_POINTS[0]?.label ?? '')
const today = todayWib()

const plan = computed(() =>
  splitVerses(
    START_POINTS.find(({ label }) => label === startLabel.value)?.surahs ?? [],
    perDay.value,
  ),
)
const lastDay = computed(() => shiftDay(today, plan.value.length - 1))

function rangeText({ name, from, to }: VerseRange): string {
  return from === to ? `${name} ${from}` : `${name} ${from}-${to}`
}

function chooseStart(label: string) {
  startLabel.value = label
  emit('done')
}
</script>

<template>
  <ToolCard title="Rencana hafalan juz 30">
    <RangeField
      v-model="perDay"
      :label="`${perDay} ayat sehari`"
      :min="1"
      :max="20"
      :value-text="`${perDay} ayat sehari`"
      @commit="emit('done')"
    />
    <div class="explorer-tabs sliding-row">
      <Button
        v-for="point in START_POINTS"
        :key="point.label"
        :variant="point.label === startLabel ? 'default' : 'outline'"
        type="button"
        :aria-pressed="point.label === startLabel"
        @click="chooseStart(point.label)"
      >
        {{ point.label }}
      </Button>
      <RowHints />
    </div>
    <p
      class="plan-result arrow-room"
      role="status"
    >
      Selesai dalam {{ plan.length }} hari
    </p>
    <p class="tool-lead">
      Mulai hari ini, juz 30 rampung pada {{ formatDate(lastDay, 'long') }}.
    </p>
    <ol class="plan-days">
      <li
        v-for="(day, index) in plan.slice(0, PREVIEW_DAYS)"
        :key="index"
      >
        <span class="plan-day">Hari {{ index + 1 }}</span>
        <span>{{ day.map(rangeText).join(', ') }}</span>
      </li>
    </ol>
    <ChoiceArrow
      :choice="startLabel"
      from="[aria-pressed='true']"
      to=".plan-result"
    />
  </ToolCard>
</template>
