<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import RangeField from '@/shared/components/RangeField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { shapeFacts, type Shape } from '../utils/shapeFacts'

const emit = defineEmits<{ done: [] }>()

const SHAPES: { id: Shape; label: string; formula: string }[] = [
  { id: 'rectangle', label: 'Persegi panjang', formula: 'panjang × lebar' },
  { id: 'triangle', label: 'Segitiga', formula: 'alas × tinggi ÷ 2' },
  { id: 'circle', label: 'Lingkaran', formula: 'π × jari-jari × jari-jari' },
]
const shape = ref<Shape>('rectangle')
const width = ref(12)
const height = ref(8)

const active = computed(() => SHAPES.find(({ id }) => id === shape.value))
const facts = computed(() => shapeFacts(shape.value, width.value, height.value))

function round(value: number): string {
  return formatNumber(Math.round(value * 100) / 100)
}

function choose(id: Shape) {
  shape.value = id
  emit('done')
}
</script>

<template>
  <ToolCard title="Ukur bangunnya">
    <div class="explorer-tabs sliding-row">
      <Button
        v-for="item in SHAPES"
        :key="item.id"
        :variant="item.id === shape ? 'default' : 'outline'"
        type="button"
        :aria-pressed="item.id === shape"
        @click="choose(item.id)"
      >
        {{ item.label }}
      </Button>
      <RowHints />
    </div>
    <svg
      viewBox="0 0 22 22"
      class="shape-paper"
      role="img"
      :aria-label="`${active?.label}, ${width} kali ${height} sentimeter`"
    >
      <path
        d="M1 1V21M3 1V21M5 1V21M7 1V21M9 1V21M11 1V21M13 1V21M15 1V21M17 1V21M19 1V21M21 1V21M1 1H21M1 3H21M1 5H21M1 7H21M1 9H21M1 11H21M1 13H21M1 15H21M1 17H21M1 19H21M1 21H21"
        class="shape-grid"
      />
      <circle
        v-if="shape === 'circle'"
        :cx="1 + width / 2"
        :cy="21 - width / 2"
        :r="width / 2"
        class="shape-fill"
      />
      <path
        v-else-if="shape === 'triangle'"
        :d="`M1 21H${1 + width}L${1 + width / 2} ${21 - height}Z`"
        class="shape-fill"
      />
      <rect
        v-else
        x="1"
        :y="21 - height"
        :width="width"
        :height="height"
        class="shape-fill"
      />
    </svg>
    <RangeField
      v-model="width"
      :label="`${shape === 'circle' ? 'Garis tengah' : 'Alas'} ${width} cm`"
      :min="1"
      :max="20"
    />
    <RangeField
      v-if="shape !== 'circle'"
      v-model="height"
      :label="`Tinggi ${height} cm`"
      :min="1"
      :max="20"
    />
    <div role="status">
      <p class="plan-result">Luas {{ round(facts.area) }} cm²</p>
      <p class="tool-lead">
        {{ active?.formula }}. Keliling {{ round(facts.edge) }} cm.
      </p>
    </div>
    <ChoiceArrow
      :choice="shape"
      from="[aria-pressed='true']"
      to=".shape-paper"
    />
  </ToolCard>
</template>
