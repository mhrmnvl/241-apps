<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import type { SchoolProfileAbout } from '../types'
import { visionContent } from '../utils/visionContent'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ about: SchoolProfileAbout }>()

const chosenLabel = ref('')
const isFromGate = ref(false)
const layers = computed(() => visionContent(props.about))
const canChooseLayer = computed(() => layers.value.length > 1)
const activeIndex = computed(() =>
  Math.max(
    0,
    layers.value.findIndex(({ label }) => label === chosenLabel.value),
  ),
)
const activeLayer = computed(() => layers.value[activeIndex.value])

const bands = computed(() =>
  layers.value
    .map(({ label }, index, visibleLayers) => {
      const depth = visibleLayers.length - index - 1
      const width = 270 - depth * 62
      const top = 2 + depth * 70
      const height = 372 - top
      return {
        label,
        index,
        labelY: top + (index === 0 ? 94 : 44),
        path: `M280 ${top} C${280 - width * 0.55} ${top + height * 0.13} ${283 - width} ${top + height * 0.26} ${280 - width} ${top + height * 0.56} L${278 - width} 366 L${280 + width} 368 L${279 + width} ${top + height * 0.56} C${278 + width} ${top + height * 0.27} ${280 + width * 0.56} ${top + height * 0.12} 280 ${top} Z`,
      }
    })
    .reverse(),
)

function choose(label: string, isGate: boolean) {
  chosenLabel.value = label
  isFromGate.value = isGate
}
</script>

<template>
  <section
    v-if="activeLayer"
    id="visi-misi"
    class="vision-section"
    :class="{ 'vision-section--interactive': canChooseLayer }"
    aria-labelledby="vision-heading"
  >
    <div class="vision-copy">
      <LandingSectionHead
        id="vision-heading"
        :title="canChooseLayer ? 'Visi dan misi' : activeLayer.label"
        :lead="
          canChooseLayer ? 'Pilih bagian gerbang untuk membaca isinya.' : ''
        "
      />
      <div
        v-if="canChooseLayer"
        class="marker-tabs sliding-row marker-tabs--on-dark"
        role="group"
        aria-label="Bagian gerbang"
      >
        <Button
          v-for="(layer, index) in layers"
          :key="layer.label"
          class="marker-tab"
          variant="ghost"
          type="button"
          :aria-pressed="index === activeIndex"
          @click="choose(layer.label, false)"
        >
          {{ layer.label }}
        </Button>
        <RowHints />
      </div>
      <div
        class="vision-lines"
        :class="{ 'arrow-room': canChooseLayer }"
        :role="canChooseLayer ? 'status' : undefined"
      >
        <p
          v-if="activeLayer.lines.length === 1"
          class="vision-statement"
        >
          {{ activeLayer.lines[0] }}
        </p>
        <ol
          v-else
          class="vision-list"
        >
          <li
            v-for="(line, index) in activeLayer.lines"
            :key="index"
          >
            {{ line }}
          </li>
        </ol>
      </div>
    </div>

    <svg
      class="vision-gate"
      viewBox="0 0 560 372"
      aria-hidden="true"
    >
      <g
        v-for="band in bands"
        :key="band.label"
        class="vision-band"
        :class="[
          `vision-band--${band.index}`,
          { 'vision-band--active': band.index === activeIndex },
        ]"
        v-on="canChooseLayer ? { click: () => choose(band.label, true) } : {}"
      >
        <path :d="band.path" />
        <text
          x="280"
          :y="band.labelY"
          text-anchor="middle"
        >
          {{ band.label }}
        </text>
      </g>
    </svg>
    <ChoiceArrow
      v-if="canChooseLayer"
      :choice="`${isFromGate} ${activeIndex}`"
      :from="
        isFromGate
          ? '.vision-band--active text'
          : '.marker-tab[aria-pressed=true]'
      "
      :to="
        isFromGate
          ? '.vision-statement, .vision-list li:first-child'
          : '.vision-gate'
      "
    />
  </section>
</template>
