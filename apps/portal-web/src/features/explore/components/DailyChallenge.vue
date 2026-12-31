<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatWeekday,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import { recentDays, streakLength } from '@/shared/utils/dayMath'
import { readSavedList, saveList } from '@/shared/utils/savedList'
import { DAILY_CHALLENGES } from '../data/dailyChallenges'

const emit = defineEmits<{ done: [] }>()

const STORAGE_KEY = 'portal-challenge-days'
const KEPT_DAYS = 60
const STREAK_FOR_STAMP = 3
const DAY_MS = 86_400_000

const today = todayWib()
const week = recentDays(today, 7)
const doneDays = ref(readSavedList(STORAGE_KEY))
const isDone = computed(() => doneDays.value.includes(today))
const streak = computed(() => streakLength(doneDays.value, today))
const challenge =
  DAILY_CHALLENGES[
    (Date.parse(`${today}T00:00:00Z`) / DAY_MS) % DAILY_CHALLENGES.length
  ]

function toggle() {
  doneDays.value = isDone.value
    ? doneDays.value.filter((day) => day !== today)
    : [...doneDays.value, today].slice(-KEPT_DAYS)
  saveList(STORAGE_KEY, doneDays.value)
  if (streak.value >= STREAK_FOR_STAMP) emit('done')
}
</script>

<template>
  <article
    class="challenge"
    aria-labelledby="challenge-title"
  >
    <div>
      <h3
        id="challenge-title"
        class="tool-title"
      >
        Tantangan hari ini
      </h3>
      <p class="challenge-text">{{ challenge }}</p>
      <Button
        type="button"
        :aria-pressed="isDone"
        @click="toggle"
      >
        {{ isDone ? 'Sudah, alhamdulillah' : 'Tandai selesai' }}
      </Button>
    </div>
    <div>
      <ol class="challenge-week marker-panel marker-panel--white marker-frame">
        <li
          v-for="day in week"
          :key="day"
          :class="{ 'challenge-day--done': doneDays.includes(day) }"
        >
          <span class="challenge-dot" />
          {{ formatWeekday(day).slice(0, 3) }}
          <span
            v-if="doneDays.includes(day)"
            class="sr-only"
            >selesai</span
          >
        </li>
      </ol>
      <p
        class="tool-lead"
        role="status"
      >
        {{
          streak > 0
            ? `${streak} hari berturut-turut.`
            : 'Kembali besok untuk tantangan baru.'
        }}
      </p>
    </div>
    <ChoiceArrow
      :choice="String(isDone)"
      from="[aria-pressed='true']"
      to=".challenge-week"
    />
  </article>
</template>
