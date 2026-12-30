<script setup lang="ts">
import type { Uniform } from '../data/sampleSchoolLife'

defineProps<{ uniform: Uniform }>()
</script>

<template>
  <svg
    class="uniform-figure"
    viewBox="0 0 360 400"
    role="img"
    :aria-label="`Siswa dan siswi memakai seragam ${uniform.name}`"
  >
    <ellipse
      cx="180"
      cy="386"
      rx="170"
      ry="12"
      class="uniform-shadow"
    />
    <g class="uniform-skin">
      <circle
        cx="51"
        cy="248"
        r="12"
      />
      <circle
        cx="159"
        cy="248"
        r="12"
      />
      <circle
        cx="205"
        cy="248"
        r="11"
      />
      <circle
        cx="307"
        cy="248"
        r="11"
      />
      <path
        d="M94 106H116V140H94Z"
        class="uniform-neck"
      />
      <ellipse
        cx="105"
        cy="90"
        rx="27"
        ry="32"
      />
    </g>
    <g class="uniform-shoe">
      <path
        d="M62 384C62 372 74 368 98 370V384ZM148 384C148 372 136 368 112 370V384Z"
      />
      <path
        d="M222 384C222 373 232 369 252 370V384ZM290 384C290 373 280 369 260 370V384Z"
      />
      <path
        d="M77 78C75 50 86 42 105 42C124 42 135 50 133 78C118 72 92 72 77 78Z"
      />
    </g>
    <g :fill="uniform.bottom">
      <path d="M68 232H142L140 374H111L105 272L99 374H70Z" />
      <path d="M224 232H288L302 374H210Z" />
    </g>
    <g
      :fill="uniform.top"
      class="uniform-top"
    >
      <path d="M76 137C54 141 46 158 44 184L39 240H63L74 186Z" />
      <path d="M134 137C156 141 164 158 166 184L171 240H147L136 186Z" />
      <path d="M76 137C86 130 124 130 134 137L142 246H68Z" />
      <path d="M228 150C208 154 200 168 198 190L194 240H216L226 194Z" />
      <path d="M284 150C304 154 312 168 314 190L318 240H296L286 194Z" />
      <path d="M226 150C238 142 274 142 286 150L294 280H218Z" />
    </g>
    <path
      d="M88 131L105 152L122 131L130 137L112 164H98L80 137Z"
      class="uniform-collar"
    />
    <rect
      x="118"
      y="176"
      width="14"
      height="10"
      rx="2"
      class="uniform-badge"
    />
    <g
      :fill="uniform.scarf"
      class="uniform-top"
    >
      <path
        d="M256 42C224 42 216 66 217 94C218 126 208 142 202 168C232 188 280 188 310 168C304 142 294 126 295 94C296 66 288 42 256 42Z"
      />
    </g>
    <ellipse
      cx="256"
      cy="92"
      rx="24"
      ry="28"
      class="uniform-skin"
    />
  </svg>
</template>
