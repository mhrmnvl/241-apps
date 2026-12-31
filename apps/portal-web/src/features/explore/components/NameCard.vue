<script setup lang="ts">
import { computed, ref } from 'vue'
import { CARD_GATE, nameSize, type CardTheme } from '../data/cardThemes'

const props = defineProps<{
  name: string
  dream: string
  theme: CardTheme
  hasBadge: boolean
}>()

const drawingRef = ref<SVGSVGElement | null>(null)
const shownName = computed(() => props.name.trim() || 'Namamu')

defineExpose({ drawingRef })
</script>

<template>
  <svg
    ref="drawingRef"
    viewBox="0 0 1080 1350"
    class="name-card"
    role="img"
    :aria-label="`Kartu ${shownName}`"
    font-family="Poppins, Arial, sans-serif"
    text-anchor="middle"
  >
    <defs>
      <clipPath id="card-window">
        <path
          :d="CARD_GATE"
          transform="translate(240 330) scale(.8) translate(-240 -330)"
        />
      </clipPath>
    </defs>
    <rect
      width="1080"
      height="1350"
      :fill="theme.paper"
    />
    <g transform="translate(216 60) scale(1.35)">
      <path
        :d="CARD_GATE"
        :fill="theme.band"
      />
      <path
        :d="CARD_GATE"
        :fill="theme.paper"
        transform="translate(240 330) scale(.92) translate(-240 -330)"
      />
      <path
        :d="CARD_GATE"
        :fill="theme.band"
        transform="translate(240 330) scale(.84) translate(-240 -330)"
      />
      <g clip-path="url(#card-window)">
        <rect
          width="480"
          height="640"
          :fill="theme.sky"
        />
        <circle
          cx="240"
          cy="236"
          r="50"
          :fill="theme.sun"
        />
        <path
          d="M40 410L160 276L236 356L326 256L450 410V600H40Z"
          :fill="theme.hills"
        />
        <path
          d="M30 416C150 390 330 390 450 416V620H30Z"
          :fill="theme.field"
        />
        <path
          d="M218 448H262L318 620H162Z"
          fill="#fbe3a6"
        />
        <path
          d="M166 372H314V452H166Z"
          fill="#fff6dc"
        />
        <path
          d="M150 374L182 330H298L330 374Z"
          fill="#c2643c"
        />
        <path
          d="M220 452V414A20 20 0 0 1 260 414V452Z"
          fill="#1d3b73"
        />
      </g>
      <path
        v-if="hasBadge"
        d="M240 22L252 48L280 51L259 70L265 98L240 84L215 98L221 70L200 51L228 48Z"
        :fill="theme.sun"
        stroke="#12264f"
        stroke-width="3"
      />
    </g>
    <text
      x="540"
      y="1060"
      :font-size="nameSize(shownName)"
      font-weight="800"
      letter-spacing="-3"
      :fill="theme.ink"
    >
      {{ shownName }}
    </text>
    <text
      v-if="dream.trim()"
      x="540"
      y="1140"
      font-size="44"
      font-weight="600"
      :fill="theme.ink"
    >
      Ingin jadi {{ dream.trim() }}
    </text>
    <text
      x="540"
      y="1262"
      font-size="34"
      font-weight="600"
      :fill="theme.ink"
    >
      {{
        hasBadge
          ? 'Penjelajah MTs Persis 241 Al-Ikhlash'
          : 'MTs Persis 241 Al-Ikhlash'
      }}
    </text>
  </svg>
</template>
