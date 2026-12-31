<script setup lang="ts">
defineProps<{ bearing: number }>()

const POINTS = [
  { label: 'U', x: 100, y: 30 },
  { label: 'T', x: 176, y: 106 },
  { label: 'S', x: 100, y: 184 },
  { label: 'B', x: 24, y: 106 },
]
</script>

<template>
  <section
    id="kiblat"
    class="prayer-qibla"
    aria-labelledby="qibla-heading"
  >
    <div>
      <h2
        id="qibla-heading"
        class="landing-heading"
      >
        Arah kiblat
      </h2>
      <p class="section-lead">
        Diukur dari madrasah. Samakan huruf U dengan arah utara di kompas, lalu
        menghadap ke ujung jarum yang kuning.
      </p>
    </div>
    <figure class="qibla">
      <svg
        viewBox="0 0 200 200"
        role="img"
        :aria-label="`Arah kiblat ${bearing} derajat dari utara`"
      >
        <circle
          cx="100"
          cy="100"
          r="92"
          class="qibla-dial"
        />
        <text
          v-for="point in POINTS"
          :key="point.label"
          :x="point.x"
          :y="point.y"
          text-anchor="middle"
        >
          {{ point.label }}
        </text>
        <g :transform="`rotate(${bearing} 100 100)`">
          <path
            d="M100 38L112 100H88Z"
            class="qibla-needle"
          />
          <path
            d="M100 152L112 100H88Z"
            class="qibla-tail"
          />
        </g>
      </svg>
      <figcaption>Kiblat {{ bearing }}° dari utara</figcaption>
    </figure>
  </section>
</template>
