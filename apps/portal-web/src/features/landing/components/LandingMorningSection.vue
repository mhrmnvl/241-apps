<script setup lang="ts">
import sleepDrawing from '../assets/coretan-moon.svg'
import wakeDrawing from '../assets/coretan-alarm.svg'
import leaveDrawing from '../assets/coretan-bag-light.svg'
import bellDrawing from '../assets/coretan-bell.svg'
import { computed, ref } from 'vue'
import RangeField from '@/shared/components/RangeField.vue'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import { shiftDay } from '@/shared/utils/dayMath'
import { clockLabel, minutesOfDay } from '@/shared/utils/prayerCalendar'
import type { ClassTimetable } from '../types'
import { morningPlan } from '../utils/morningPlan'
import { nextSchoolDay } from '../utils/nextSchoolDay'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ classroom: ClassTimetable }>()

const { today, isPending, prayerTimes } = usePrayerCalendar()

const next = computed(() => nextSchoolDay(props.classroom, today.value))
const bell = computed(() => minutesOfDay(next.value?.startTime ?? ''))
const travel = ref(20)
const ready = ref(45)
const fajr = computed(
  () => prayerTimes(shiftDay(today.value, 1))[0]?.minutes ?? null,
)
const plan = computed(() =>
  morningPlan(bell.value, travel.value, ready.value, fajr.value),
)
const steps = computed(() => [
  {
    id: 'sleep',
    drawing: sleepDrawing,
    label: 'Tidur',
    minutes: plan.value.sleep,
  },
  {
    id: 'wake',
    drawing: wakeDrawing,
    label: plan.value.wake === fajr.value ? 'Bangun, Subuh' : 'Bangun',
    minutes: plan.value.wake,
  },
  {
    id: 'leave',
    drawing: leaveDrawing,
    label: 'Berangkat',
    minutes: plan.value.leave,
  },
  { id: 'bell', drawing: bellDrawing, label: 'Bel masuk', minutes: bell.value },
])
</script>

<template>
  <section
    v-if="next"
    id="besok"
    class="morning-section"
    aria-labelledby="morning-heading"
  >
    <div class="morning-introduction">
      <LandingSectionHead
        id="morning-heading"
        title="Persiapan untuk besok"
        lead="Geser sesuai rumahmu. Hitungannya memberi delapan jam tidur dan sepuluh menit cadangan di gerbang."
      />
      <p class="morning-day">
        {{ next.dayName }}, kelas {{ classroom.classroomName }}
      </p>
      <div class="morning-inputs">
        <RangeField
          v-model="travel"
          :label="`Perjalanan ${travel} menit`"
          :min="5"
          :max="90"
          :step="5"
        />
        <RangeField
          v-model="ready"
          :label="`Bersiap ${ready} menit`"
          :min="15"
          :max="90"
          :step="5"
        />
      </div>
    </div>
    <div class="morning-route">
      <ol class="morning-steps">
        <li
          v-for="step in steps"
          :key="step.id"
          class="morning-step"
          :class="`morning-step--${step.id}`"
        >
          <img
            :src="step.drawing"
            alt=""
            width="76"
            height="76"
          />
          <strong>{{ clockLabel(step.minutes) }}</strong>
          <span>{{ step.label }}</span>
        </li>
      </ol>
      <p
        v-if="fajr === null && !isPending"
        class="morning-note"
      >
        Waktu Subuh belum ikut dihitung. Bangunlah sebelum Subuh berakhir.
      </p>
    </div>
  </section>
</template>
