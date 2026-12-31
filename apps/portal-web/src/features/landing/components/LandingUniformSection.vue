<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatList,
  formatWeekday,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { useTodayWib } from '@/shared/composables/useTodayWib'
import { OUTFITS } from '../data/uniforms'
import type { UniformDay } from '../types'
import { weekdayName } from '../utils/schoolTimes'
import LandingSectionHead from './LandingSectionHead.vue'

const props = withDefaults(defineProps<{ uniforms?: UniformDay[] }>(), {
  uniforms: () => [],
})

const today = useTodayWib()
const nameOf = ({ dayOfWeek }: UniformDay) => weekdayName(dayOfWeek)
const todayOutfit = computed(() => {
  const weekday = formatWeekday(today.value)
  return props.uniforms.find((day) => nameOf(day) === weekday)?.outfit
})
const chosenId = ref<string>()
const outfit = computed(
  () =>
    OUTFITS.find(({ id }) => id === (chosenId.value ?? todayOutfit.value)) ??
    OUTFITS[0],
)
const targets = computed(() =>
  outfit.value.id === 'BLAZER' ? [288] : [40, 312, 555],
)
const days = computed(() =>
  formatList(
    props.uniforms.filter((day) => day.outfit === outfit.value.id).map(nameOf),
  ),
)
</script>

<template>
  <section
    v-if="uniforms.length"
    id="seragam"
    class="uniform-section"
    aria-labelledby="uniform-heading"
  >
    <div class="uniform-copy">
      <LandingSectionHead
        id="uniform-heading"
        title="Seragam madrasah"
        lead="Pilih seragam untuk melihat pakaian putra dan putri."
      />
      <div
        class="marker-tabs sliding-row"
        role="group"
        aria-label="Seragam"
      >
        <Button
          v-for="{ id, name } in OUTFITS"
          :key="id"
          class="marker-tab"
          variant="ghost"
          type="button"
          :aria-pressed="outfit.id === id"
          @click="chosenId = id"
        >
          {{ name }}
        </Button>
        <RowHints />
      </div>
    </div>
    <div class="uniform-display">
      <svg
        class="uniform-figure"
        viewBox="-20 -60 756 540"
        role="img"
        :aria-label="`Seragam ${outfit.name}`"
      >
        <path
          class="uniform-rope"
          d="M-1642 -110Q358 30 2358 -110"
        />
        <image
          :key="outfit.id"
          :href="outfit.drawing"
          x="-20"
          y="-60"
          width="756"
          height="540"
        />
        <rect
          v-for="x in targets"
          :key="x"
          class="uniform-target"
          :x="x"
          y="-60"
          width="140"
          height="12"
        />
      </svg>
      <div
        class="uniform-answer"
        role="status"
      >
        <p class="uniform-name">{{ outfit.name }}</p>
        <p class="uniform-text">{{ outfit.text }}</p>
        <p
          v-if="outfit.hasSquareHeadscarf"
          class="uniform-text"
        >
          Kerudung putri segi empat, minimal 130&nbsp;×&nbsp;130&nbsp;cm. Boleh
          lebih besar.
        </p>
        <p
          v-if="outfit.id === todayOutfit"
          class="uniform-text uniform-today"
        >
          Dipakai hari ini
        </p>
        <p
          v-if="days"
          class="uniform-text"
        >
          Dipakai {{ days }}
        </p>
      </div>
    </div>
    <ChoiceArrow
      :choice="outfit.id"
      from=".marker-tab[aria-pressed='true']"
      to=".uniform-target"
    />
  </section>
</template>
