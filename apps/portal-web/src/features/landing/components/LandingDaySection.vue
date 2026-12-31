<script setup lang="ts">
import { Pause, Play } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Slider } from '@mts241alikhlash/ui/slider'
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { SAMPLE_DAY } from '../data/sampleSchoolLife'
import type { SchoolProfileDayActivity } from '../types'
import {
  activityAt,
  clockText,
  DAY_END,
  dayPosition,
  minuteAt,
  minuteOf,
} from '../utils/dayScene'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const props = withDefaults(
  defineProps<{ dayActivities?: SchoolProfileDayActivity[] }>(),
  { dayActivities: () => [] },
)

const isSample = computed(() => props.dayActivities.length === 0)
const activities = computed(() =>
  isSample.value
    ? SAMPLE_DAY
    : props.dayActivities.map(({ startTime, title, text }) => ({
        start: minuteOf(startTime),
        title,
        text,
      })),
)
const starts = computed(() => activities.value.map(({ start }) => start))
const dayStart = computed(() => starts.value[0] ?? DAY_END)
const hasCourse = computed(() => starts.value.length > 1)
const lead = computed(() => {
  if (!hasCourse.value) return undefined
  return isSample.value
    ? 'Geser waktunya, dari subuh sampai malam, dan lihat apa yang sedang terjadi.'
    : 'Geser waktunya dan lihat apa yang sedang terjadi.'
})
const chosenMinute = ref(420)
const minute = computed({
  get: () => Math.max(chosenMinute.value, dayStart.value),
  set: (value) => (chosenMinute.value = value),
})
const isPlaying = ref(false)
const isVertical = ref(false)
const isDragging = ref(false)
let viewport: MediaQueryList | undefined
let timer: ReturnType<typeof setInterval> | undefined

const clock = computed(() => clockText(minute.value))
const activity = computed(() => activityAt(activities.value, minute.value))
const position = computed(() => dayPosition(starts.value, minute.value))

function stop() {
  clearInterval(timer)
  isPlaying.value = false
}

function togglePlay() {
  if (isPlaying.value) {
    stop()
    return
  }
  if (minute.value >= DAY_END) minute.value = dayStart.value
  isPlaying.value = true
  timer = setInterval(() => {
    minute.value = Math.min(DAY_END, minute.value + 5)
    if (minute.value >= DAY_END) stop()
  }, 90)
}

function goTo(start: number) {
  stop()
  minute.value = start
}

function follow({ clientX, clientY, currentTarget }: PointerEvent) {
  if (!isDragging.value || !(currentTarget instanceof HTMLElement)) return
  const { left, top, width, height } = currentTarget.getBoundingClientRect()
  const [offset, length] = isVertical.value
    ? [clientY - top, height]
    : [clientX - left, width]
  if (length > 0) minute.value = minuteAt(starts.value, offset / length)
}

function startDrag(event: PointerEvent) {
  stop()
  event.stopPropagation()
  const track = event.currentTarget
  if (event.button !== 0 || !(track instanceof HTMLElement)) return
  event.preventDefault()
  isDragging.value = true
  track.setPointerCapture(event.pointerId)
  track.querySelector<HTMLElement>('[role="slider"]')?.focus()
  follow(event)
}

function updateOrientation() {
  isVertical.value = viewport?.matches ?? false
}

onMounted(() => {
  if (typeof window.matchMedia !== 'function') return
  viewport = window.matchMedia('(max-width: 950px)')
  updateOrientation()
  viewport.addEventListener('change', updateOrientation)
})

onBeforeUnmount(() => {
  stop()
  viewport?.removeEventListener('change', updateOrientation)
})
</script>

<template>
  <section
    id="sehari"
    class="day-section"
    aria-labelledby="day-heading"
  >
    <LandingSectionHead
      id="day-heading"
      title="Sehari di madrasah"
      :lead="lead"
      :is-sample="isSample"
    />
    <p class="day-clock">{{ clock }}</p>
    <div class="day-card">
      <p class="day-title">{{ activity?.title }}</p>
      <p class="day-text">{{ activity?.text }}</p>
    </div>
    <HiddenLantern id="day" />

    <Button
      v-if="hasCourse"
      class="day-play"
      type="button"
      @click="togglePlay"
    >
      <component
        :is="isPlaying ? Pause : Play"
        aria-hidden="true"
      />
      {{ isPlaying ? 'Jeda' : 'Putar sehari' }}
    </Button>

    <div
      v-if="hasCourse"
      class="day-timeline"
      :style="{ '--day-position': `${position * 100}%` }"
    >
      <p
        class="marker-note day-note"
        :class="{ 'day-note--before': position > 0.62 }"
        aria-hidden="true"
      >
        <span>sedang terjadi</span>
      </p>
      <div
        class="day-track"
        @pointerdown.capture="startDrag"
        @pointermove="follow"
        @lostpointercapture="isDragging = false"
      >
        <span
          v-for="(start, index) in starts"
          :key="start"
          class="day-dot"
          :style="{
            '--dot-position': `${((index + 0.5) / starts.length) * 100}%`,
          }"
        />
        <Slider
          class="day-range"
          label="Waktu"
          :orientation="isVertical ? 'vertical' : 'horizontal'"
          :inverted="isVertical"
          :model-value="[minute]"
          :min="dayStart"
          :max="DAY_END"
          :step="5"
          :value-text="`${clock}, ${activity?.title}`"
          @update:model-value="minute = $event?.[0] ?? minute"
          @keydown="stop"
        />
      </div>
      <ul class="day-stops">
        <li
          v-for="stopItem in activities"
          :key="stopItem.start"
        >
          <Button
            type="button"
            variant="ghost"
            :aria-pressed="activity === stopItem"
            @click="goTo(stopItem.start)"
          >
            <span class="day-stop-time">{{ clockText(stopItem.start) }}</span>
            {{ stopItem.title }}
          </Button>
        </li>
      </ul>
    </div>
  </section>
</template>
