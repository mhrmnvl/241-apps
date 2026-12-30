<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import type {
  SchoolAcademicSnapshot,
  SchoolEmployeeSnapshot,
  SchoolStudentSnapshot,
} from '../types'
import { schoolMetrics } from '../utils/schoolMetrics'

const props = withDefaults(
  defineProps<{
    student?: SchoolStudentSnapshot | null
    employee?: SchoolEmployeeSnapshot | null
    academic?: SchoolAcademicSnapshot | null
  }>(),
  {
    student: null,
    employee: null,
    academic: null,
  },
)

const metrics = computed(() => schoolMetrics(props))

const bandRef = ref<HTMLElement | null>(null)
const displayValues = ref<Record<string, number>>({})
let rafId: number | null = null
let observer: IntersectionObserver | null = null
let animatedOnce = false

function isReducedMotion(): boolean {
  if (
    typeof window === 'undefined' ||
    typeof window.matchMedia !== 'function'
  ) {
    return false
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

function setFinalValues() {
  const next: Record<string, number> = {}
  for (const item of metrics.value) {
    next[item.id] = item.value
  }
  displayValues.value = next
}

function animateCountUp() {
  if (animatedOnce || metrics.value.length === 0) return
  animatedOnce = true

  if (isReducedMotion() || typeof window === 'undefined') {
    setFinalValues()
    return
  }

  const duration = 650
  const start = performance.now()
  const targets = metrics.value.map((item) => ({ ...item }))

  const step = (now: number) => {
    const progress = Math.min(1, (now - start) / duration)
    const eased = 1 - Math.pow(1 - progress, 3)

    const next: Record<string, number> = {}
    for (const item of targets) {
      next[item.id] = Math.round(item.value * eased)
    }
    displayValues.value = next

    if (progress < 1) {
      rafId = window.requestAnimationFrame(step)
    } else {
      rafId = null
      setFinalValues()
    }
  }

  rafId = window.requestAnimationFrame(step)
}

watch(metrics, () => {
  if (animatedOnce || isReducedMotion()) {
    setFinalValues()
  }
})

onMounted(() => {
  setFinalValues()
  if (metrics.value.length === 0) return
  if (isReducedMotion()) {
    animatedOnce = true
    return
  }
  if (typeof IntersectionObserver !== 'undefined' && bandRef.value) {
    observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          animateCountUp()
          observer?.disconnect()
          observer = null
        }
      },
      { threshold: 0.25 },
    )
    observer.observe(bandRef.value)
  }
})

onBeforeUnmount(() => {
  if (rafId !== null && typeof window !== 'undefined') {
    window.cancelAnimationFrame(rafId)
  }
  observer?.disconnect()
  observer = null
})
</script>

<template>
  <section
    v-if="metrics.length > 0"
    ref="bandRef"
    class="metrics-band"
    aria-label="Statistik langsung madrasah"
  >
    <div class="metrics-inner marker-panel marker-panel--white marker-frame">
      <RouterLink
        v-for="item in metrics"
        :key="item.id"
        class="metric-tile"
        :to="item.target"
      >
        <span class="metric-value">
          {{ displayValues[item.id] ?? item.value }}
        </span>
        <span class="metric-label">{{ item.label }}</span>
        <span class="metric-detail">{{ item.detail }}</span>
      </RouterLink>
    </div>
  </section>
</template>
