<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import type { SchoolProfileAbout } from '../types'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ about: SchoolProfileAbout }>()

const activeIndex = ref(0)
const isFromGate = ref(false)

const layers = computed(() => {
  const vision = props.about.vision?.trim()
  const missions = props.about.missions ?? []
  return [
    {
      label: 'Visi',
      isSample: !vision,
      lines: [vision || 'Kalimat visi madrasah akan ditulis di sini.'],
    },
    {
      label: 'Misi',
      isSample: missions.length === 0,
      lines: missions.length
        ? missions
        : [
            'Misi pertama madrasah akan ditulis di sini.',
            'Misi kedua madrasah akan ditulis di sini.',
            'Misi ketiga madrasah akan ditulis di sini.',
          ],
    },
    {
      label: 'Tujuan',
      isSample: true,
      lines: [
        'Tujuan untuk siswa akan ditulis di sini.',
        'Tujuan untuk guru akan ditulis di sini.',
        'Tujuan untuk lingkungan sekitar akan ditulis di sini.',
      ],
    },
    {
      label: 'Nilai',
      isSample: true,
      lines: [
        'Nilai yang dipegang bersama akan ditulis di sini.',
        'Contoh penerapannya sehari-hari akan ditulis di sini.',
      ],
    },
  ]
})

const activeLayer = computed(() => layers.value[activeIndex.value])

const bands = computed(() =>
  layers.value
    .map(({ label }, index) => {
      const width = 84 + index * 62
      const top = 212 - index * 70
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

function choose(index: number, isGate: boolean) {
  activeIndex.value = index
  isFromGate.value = isGate
}
</script>

<template>
  <section
    id="visi-misi"
    class="vision-section"
    aria-labelledby="vision-heading"
  >
    <div class="vision-copy">
      <LandingSectionHead
        id="vision-heading"
        title="Visi, misi, dan tujuan"
        lead="Pilih bagian gerbang untuk membaca isinya."
      />
      <div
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
          @click="choose(index, false)"
        >
          {{ layer.label }}
        </Button>
        <RowHints />
      </div>
      <div
        class="vision-lines arrow-room"
        role="status"
      >
        <p
          v-if="activeLayer?.lines.length === 1"
          class="vision-statement"
        >
          {{ activeLayer.lines[0] }}
        </p>
        <ol
          v-else
          class="vision-list"
        >
          <li
            v-for="line in activeLayer?.lines"
            :key="line"
          >
            {{ line }}
          </li>
        </ol>
        <p
          v-if="activeLayer?.isSample"
          class="sample-note"
        >
          <Badge variant="default">Contoh</Badge>
          Belum isi resmi madrasah.
        </p>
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
        @click="choose(band.index, true)"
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
