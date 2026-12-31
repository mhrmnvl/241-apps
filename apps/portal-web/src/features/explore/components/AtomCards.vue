<script setup lang="ts">
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { ELEMENTS } from '../data/elements'
import { electronShells } from '../utils/electronShells'

const emit = defineEmits<{ done: [] }>()

const OPENED_FOR_STAMP = 5
const FIRST_RADIUS = 22
const RADIUS_STEP = 17
const place = ref(5)
const opened = new Set<number>()

const element = computed(() => ELEMENTS[place.value])
const shells = computed(() =>
  electronShells(place.value + 1).map((count, shell) => {
    const radius = FIRST_RADIUS + shell * RADIUS_STEP
    const electrons = Array.from({ length: count }, (_, index) => {
      const angle = (index / count) * 2 * Math.PI - Math.PI / 2
      return {
        x: 100 + radius * Math.cos(angle),
        y: 100 + radius * Math.sin(angle),
      }
    })
    return { radius, electrons }
  }),
)

function open(index: number) {
  place.value = index
  opened.add(index)
  if (opened.size === OPENED_FOR_STAMP) emit('done')
}
</script>

<template>
  <ToolCard
    title="Dua puluh atom pertama"
    class="tool--wide"
  >
    <div class="atoms">
      <div class="atom-grid">
        <button
          v-for="(item, index) in ELEMENTS"
          :key="item.symbol"
          type="button"
          class="atom-key"
          :aria-label="`${item.name}, nomor ${index + 1}`"
          :aria-pressed="index === place"
          @click="open(index)"
        >
          <span>{{ index + 1 }}</span>
          <strong>{{ item.symbol }}</strong>
        </button>
      </div>
      <svg
        viewBox="0 0 200 200"
        class="atom"
        role="img"
        :aria-label="`${element?.name} punya ${place + 1} elektron di ${shells.length} kulit`"
      >
        <g
          v-for="shell in shells"
          :key="shell.radius"
        >
          <circle
            cx="100"
            cy="100"
            :r="shell.radius"
            class="atom-shell"
          />
          <circle
            v-for="(electron, index) in shell.electrons"
            :key="index"
            :cx="electron.x"
            :cy="electron.y"
            r="4.5"
            class="atom-electron"
          />
        </g>
        <circle
          cx="100"
          cy="100"
          r="14"
          class="atom-core"
        />
        <text
          x="100"
          y="105"
          text-anchor="middle"
          class="atom-text"
        >
          {{ element?.symbol }}
        </text>
      </svg>
      <div
        class="atom-facts"
        role="status"
      >
        <p class="plan-result">{{ element?.name }}</p>
        <p class="tool-lead">{{ element?.use }}</p>
        <p class="tool-lead">
          Kulit elektron:
          {{ shells.map(({ electrons }) => electrons.length).join(', ') }}
        </p>
      </div>
    </div>
    <ChoiceArrow
      :choice="place"
      from=".atom-key[aria-pressed='true']"
      to=".atom g:last-of-type"
    />
  </ToolCard>
</template>
