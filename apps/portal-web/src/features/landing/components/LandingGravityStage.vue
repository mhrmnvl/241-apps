<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref, toRef } from 'vue'
import { useGravityStage } from '../composables/useGravityStage'

const props = defineProps<{
  pills: string[]
}>()

const stageRef = ref<HTMLElement | null>(null)

const {
  reducedMotion,
  isMoving,
  bodies,
  stageBounds,
  normalizedPills,
  dropPills,
  hopBody,
  onPointerDown,
  onPointerMove,
  onPointerUp,
} = useGravityStage(toRef(props, 'pills'), stageRef)

const NOTE_WIDTH = 190
const noteId = computed(() => {
  if (isMoving.value) return null
  const top = Math.min(...bodies.value.map(({ y }) => y))
  const topRow = bodies.value.filter(({ y }) => y < top + 20)
  const last = topRow.reduce<(typeof topRow)[number] | null>(
    (right, body) => (right && right.x > body.x ? right : body),
    null,
  )
  if (!last) return null
  const end = last.x + last.width + NOTE_WIDTH
  return end < stageBounds.value.width ? last.id : null
})

function labelFor(id: string): string {
  return normalizedPills.value.find((item) => item.id === id)?.label ?? ''
}
</script>

<template>
  <section
    v-if="normalizedPills.length > 0"
    id="facts"
    class="gravity-section"
    aria-labelledby="gravity-stage-title"
  >
    <div class="gravity-inner">
      <div class="gravity-header">
        <div>
          <h2
            id="gravity-stage-title"
            class="gravity-title landing-heading"
          >
            Fakta singkat madrasah
          </h2>
          <p class="gravity-subtitle">
            <template v-if="reducedMotion">
              Program dan data madrasah.
            </template>
            <template v-else>
              Seret atau ketuk kapsulnya untuk bermain.
            </template>
          </p>
        </div>

        <Button
          v-if="!reducedMotion"
          variant="outline"
          type="button"
          @click="dropPills"
        >
          Jatuhkan ulang
        </Button>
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
          :class="`gravity-pill--${index % 4}`"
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
          <span
            v-if="body.id === noteId"
            class="gravity-note marker-note"
            aria-hidden="true"
            >ketuk</span
          >
        </button>
      </div>
    </div>
  </section>
</template>
