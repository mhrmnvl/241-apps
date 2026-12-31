<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatWeekday,
  toTimeInput,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { SCHOOL_DAYS } from '../data/schoolDays'
import type { ClassTimetable } from '../types'
import { currentLesson } from '../utils/currentLesson'
import { dottedTime } from '../utils/schoolTimes'
import LandingSectionHead from './LandingSectionHead.vue'

const ROW_REM = 3.1875

const props = defineProps<{
  classroom: ClassTimetable
  classNames: string[]
}>()
const emit = defineEmits<{ choose: [name: string] }>()

const now = ref(new Date())
const pressedDay = ref('')
const list = ref<HTMLElement | null>(null)
const runningShift = ref(0)
let timer: ReturnType<typeof setInterval> | undefined

const options = computed(() =>
  props.classNames.map((name) => ({ value: name, label: name })),
)
const today = computed(() => formatWeekday(todayWib(now.value)))
const days = computed(() =>
  props.classroom.days.map(({ day, slots }) => ({
    name: SCHOOL_DAYS[day],
    slots,
  })),
)
const chosen = computed(
  () =>
    days.value.find(({ name }) => name === pressedDay.value) ??
    days.value.find(({ name }) => name === today.value) ??
    days.value[0],
)
const running = computed(() =>
  chosen.value?.name === today.value
    ? currentLesson(chosen.value.slots, toTimeInput(now.value))
    : -1,
)

function measure() {
  const row = list.value?.querySelector<HTMLElement>('.lesson--running')
  const first = list.value?.querySelector<HTMLElement>('.lesson')
  if (!row || !first) return
  const extra = row.offsetHeight - ROW_REM * remSize()
  runningShift.value = row.offsetTop - first.offsetTop + extra / 2
}

function remSize(): number {
  return parseFloat(getComputedStyle(document.documentElement).fontSize) || 16
}

watch([running, chosen], measure, { flush: 'post' })

onMounted(() => {
  measure()
  window.addEventListener('resize', measure)
  timer = setInterval(() => {
    now.value = new Date()
  }, 30_000)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  window.removeEventListener('resize', measure)
})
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
        title="Jadwal pelajaran"
      />
      <div class="timetable-choices">
        <SelectFilter
          v-if="classNames.length > 1"
          class="timetable-class"
          label="Kelas"
          :model-value="classroom.classroomName"
          :options="options"
          @update:model-value="emit('choose', $event)"
        />
        <p
          v-else
          class="timetable-class"
        >
          Kelas {{ classroom.classroomName }}
        </p>
        <div
          class="marker-tabs sliding-row"
          role="group"
          aria-label="Hari"
        >
          <Button
            v-for="{ name } in days"
            :key="name"
            class="marker-tab"
            variant="ghost"
            type="button"
            :aria-pressed="name === chosen?.name"
            @click="pressedDay = name"
          >
            {{ name }}
          </Button>
          <RowHints />
        </div>
      </div>
    </div>
    <div class="timetable-sheet">
      <ol
        ref="list"
        class="lessons marker-panel marker-panel--white marker-frame"
      >
        <li
          v-for="(lesson, index) in chosen?.slots"
          :key="index"
          class="lesson"
          :class="{ 'lesson--running': index === running }"
          :aria-current="index === running ? 'time' : undefined"
        >
          <span class="lesson-time"
            ><span>{{ dottedTime(lesson.startTime) }}</span
            ><span class="lesson-dash">–</span
            ><span>{{ dottedTime(lesson.endTime) }}</span></span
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
        :style="{ '--running-shift': `${runningShift}px` }"
        aria-hidden="true"
        data-arrow-avoid
      >
        jam ini
      </p>
    </div>
    <ChoiceArrow
      :choice="`${classroom.classroomName} ${chosen?.name}`"
      from=".marker-tab[aria-pressed='true']"
      to=".lessons"
    />
  </section>
</template>
