<script setup lang="ts">
import BreathingGuide from './BreathingGuide.vue'
import DailyChallenge from './DailyChallenge.vue'
import DayCountdown from './DayCountdown.vue'
import DhikrCounter from './DhikrCounter.vue'
import FocusTimer from './FocusTimer.vue'
import GradeCalculator from './GradeCalculator.vue'
import MemorizationPlanner from './MemorizationPlanner.vue'
import PrayerClock from './PrayerClock.vue'
import SavingsPlanner from './SavingsPlanner.vue'
import StudyPlanner from './StudyPlanner.vue'
import TaskList from './TaskList.vue'

const emit = defineEmits<{ earn: [stamp: string] }>()
</script>

<template>
  <section
    id="daily"
    class="zone zone--daily"
    aria-labelledby="daily-heading"
  >
    <h2
      id="daily-heading"
      class="landing-heading"
    >
      Untuk setiap hari
    </h2>
    <PrayerClock />
    <DayCountdown />
    <DailyChallenge
      id="challenge"
      @done="emit('earn', 'challenge')"
    />
    <div class="zone-pair">
      <MemorizationPlanner
        id="memorization"
        @done="emit('earn', 'memorization')"
      />
      <StudyPlanner
        id="study"
        @done="emit('earn', 'study')"
      />
      <TaskList
        id="tasks"
        @done="emit('earn', 'tasks')"
      />
      <FocusTimer
        id="focus"
        @done="emit('earn', 'focus')"
      />
      <GradeCalculator
        id="grade"
        @done="emit('earn', 'grade')"
      />
      <SavingsPlanner
        id="savings"
        @done="emit('earn', 'savings')"
      />
      <DhikrCounter
        id="dhikr"
        @done="emit('earn', 'dhikr')"
      />
      <BreathingGuide
        id="breath"
        @done="emit('earn', 'breath')"
      />
    </div>
  </section>
</template>
