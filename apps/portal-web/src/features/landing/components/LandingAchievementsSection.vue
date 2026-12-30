<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import {
  ACHIEVEMENT_FIELDS,
  SAMPLE_ACHIEVEMENTS,
  type AchievementField,
} from '../data/sampleActivities'
import AchievementIcon from './AchievementIcon.vue'
import { revealTab } from '../utils/revealTab'
import LandingSectionHead from './LandingSectionHead.vue'

const activeField = ref<AchievementField | null>(null)
const achievements = computed(() =>
  SAMPLE_ACHIEVEMENTS.filter(
    ({ field }) => !activeField.value || field === activeField.value,
  ),
)
</script>

<template>
  <section
    id="prestasi"
    class="achievements-section"
    aria-labelledby="achievements-heading"
  >
    <div class="achievements-heading">
      <LandingSectionHead
        id="achievements-heading"
        title="Rak prestasi"
        lead="Pilih bidangnya untuk melihat piala di rak itu."
        is-sample
      />
      <div
        class="marker-tabs marker-tabs--on-dark"
        role="group"
        aria-label="Bidang prestasi"
        @click="revealTab"
        @focusin="revealTab"
      >
        <Button
          v-for="field in [null, ...ACHIEVEMENT_FIELDS]"
          :key="field ?? 'all'"
          class="marker-tab"
          variant="ghost"
          type="button"
          :aria-pressed="activeField === field"
          @click="activeField = field"
        >
          {{ field ?? 'Semua' }}
        </Button>
      </div>
    </div>
    <ul class="shelf">
      <li
        v-for="item in achievements"
        :key="item.id"
        class="shelf-item"
      >
        <AchievementIcon :kind="item.kind" />
        <div class="shelf-label">
          <h3 class="shelf-title">{{ item.title }}</h3>
          <p class="shelf-detail">{{ item.detail }}</p>
        </div>
      </li>
    </ul>
  </section>
</template>
