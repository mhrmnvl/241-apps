<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatWeekday,
  toTimeInput,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { SAMPLE_TIMETABLE } from '../data/sampleTimetable'
import { currentLesson } from '../utils/currentLesson'
import { revealTab } from '../utils/revealTab'
import LandingSectionHead from './LandingSectionHead.vue'

const now = ref(new Date())
const today = computed(() => formatWeekday(todayWib(now.value)))
const isSchoolDay = SAMPLE_TIMETABLE.some(({ day }) => day === today.value)
const chosen = ref(isSchoolDay ? today.value : 'Senin')
let timer: ReturnType<typeof setInterval> | undefined

const lessons = computed(
  () => SAMPLE_TIMETABLE.find(({ day }) => day === chosen.value)?.lessons ?? [],
)
const running = computed(() =>
  chosen.value === today.value
    ? currentLesson(lessons.value, toTimeInput(now.value))
    : -1,
)

onMounted(() => {
  timer = setInterval(() => {
    now.value = new Date()
  }, 30_000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <section
    id="jadwal"
    class="timetable-section"
    aria-labelledby="timetable-heading"
  >
    <div class="timetable-introduction">
      <LandingSectionHead
        id="timetable-heading"
        title="Hari ini belajar apa?"
        is-sample
      />
      <div
        class="marker-tabs"
        role="group"
        aria-label="Hari"
        @click="revealTab"
        @focusin="revealTab"
      >
        <Button
          v-for="{ day } in SAMPLE_TIMETABLE"
          :key="day"
          class="marker-tab"
          variant="ghost"
          type="button"
          :aria-pressed="day === chosen"
          @click="chosen = day"
        >
          {{ day }}
        </Button>
      </div>
    </div>
    <div class="timetable-sheet">
      <ol class="lessons marker-panel marker-panel--white marker-frame">
        <li
          v-for="(lesson, index) in lessons"
          :key="lesson.start"
          class="lesson"
          :class="{ 'lesson--running': index === running }"
          :aria-current="index === running ? 'time' : undefined"
        >
          <span class="lesson-time"
            ><span>{{ lesson.start }}</span
            ><span class="lesson-dash">–</span
            ><span>{{ lesson.end }}</span></span
          >
          <span class="lesson-name">{{ lesson.name }}</span>
          <span
            v-if="index === running"
            class="lesson-now"
            >Sedang berlangsung</span
          >
        </li>
      </ol>
      <p
        v-if="running >= 0"
        class="timetable-note marker-note"
        :style="{ '--running': running }"
        aria-hidden="true"
      >
        jam ini
      </p>
    </div>
  </section>
</template>
