<script setup lang="ts">
import { ref, toRef } from 'vue'
import { useGravityStage } from '../composables/useGravityStage'

const props = defineProps<{
  pills: string[]
}>()

const stageRef = ref<HTMLElement | null>(null)

const {
  reducedMotion,
  bodies,
  stageBounds,
  normalizedPills,
  dropPills,
  hopBody,
  onPointerDown,
  onPointerMove,
  onPointerUp,
} = useGravityStage(toRef(props, 'pills'), stageRef)

function labelFor(id: string): string {
  return normalizedPills.value.find((item) => item.id === id)?.label ?? ''
}
</script>

<template>
  <section
    v-if="normalizedPills.length > 0"
    class="gravity-section"
    aria-labelledby="gravity-stage-title"
  >
    <div class="gravity-inner">
      <div class="gravity-header">
        <div>
          <p class="gravity-kicker">Pilar &amp; Fakta Madrasah</p>
          <h2
            id="gravity-stage-title"
            class="gravity-title"
          >
            Keseharian belajar yang terukur dan hidup.
          </h2>
          <p class="gravity-subtitle">
            <template v-if="reducedMotion">
              Ringkasan pilar pembelajaran dan fakta aktif madrasah.
            </template>
            <template v-else>
              Seret atau ketuk tiap kapsul untuk melihat susunan pilar dan data
              aktif madrasah.
            </template>
          </p>
        </div>

        <button
          v-if="!reducedMotion"
          type="button"
          class="gravity-reset-btn"
          @click="dropPills"
        >
          Jatuhkan ulang
        </button>
      </div>

      <div
        v-if="reducedMotion"
        class="gravity-stage gravity-stage--static"
        data-reduced-motion="true"
      >
        <ul class="gravity-static-list">
          <li
            v-for="pill in normalizedPills"
            :key="pill.id"
            class="gravity-static-item"
          >
            {{ pill.label }}
          </li>
        </ul>
      </div>

      <div
        v-else
        ref="stageRef"
        class="gravity-stage"
        data-reduced-motion="false"
        :style="{ height: `${stageBounds.height}px` }"
        @pointermove="onPointerMove"
        @pointerup="onPointerUp"
        @pointercancel="onPointerUp"
      >
        <button
          v-for="(body, index) in bodies"
          :key="body.id"
          type="button"
          class="gravity-pill"
          :class="{ 'gravity-pill--accent': index % 3 === 0 }"
          :style="{
            width: `${body.width}px`,
            height: `${body.height}px`,
            transform: `translate3d(${body.x}px, ${body.y}px, 0) rotate(${body.angle}deg)`,
          }"
          @pointerdown="onPointerDown($event, body.id)"
          @keydown.enter.prevent="hopBody(body.id)"
          @keydown.space.prevent="hopBody(body.id)"
        >
          {{ labelFor(body.id) }}
        </button>
      </div>
    </div>
  </section>
</template>
