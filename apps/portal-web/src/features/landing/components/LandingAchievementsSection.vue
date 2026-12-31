<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import AchievementIcon from './AchievementIcon.vue'
import LandingSectionHead from './LandingSectionHead.vue'
import type { SchoolAchievement } from '../types'
import { trophyKind } from '../utils/trophyKind'

const props = defineProps<{ achievements: SchoolAchievement[] }>()

const activeField = ref<string | null>(null)
const fields = computed(() => {
  const names = props.achievements.flatMap(({ fieldName }) => fieldName || [])
  const known = [...new Set(names)]
  const hasOthers = names.length < props.achievements.length
  return known.length + Number(hasOthers) > 1 ? known : []
})
const visible = computed(() =>
  props.achievements.filter(
    ({ fieldName }) => !activeField.value || fieldName === activeField.value,
  ),
)

function detailOf({ rank, levelName, achievedOn }: SchoolAchievement): string {
  const date = achievedOn ? formatDate(achievedOn, 'long') : ''
  return [rank, levelName, date].filter(Boolean).join(', ')
}
</script>

<template>
  <section
    v-if="achievements.length"
    id="prestasi"
    class="achievements-section"
    aria-labelledby="achievements-heading"
  >
    <div class="achievements-heading">
      <LandingSectionHead
        id="achievements-heading"
        title="Prestasi siswa"
        :lead="
          fields.length ? 'Pilih bidang untuk melihat prestasinya.' : undefined
        "
      />
      <div
        v-if="fields.length"
        class="marker-tabs sliding-row marker-tabs--on-dark"
        role="group"
        aria-label="Bidang prestasi"
      >
        <Button
          v-for="field in [null, ...fields]"
          :key="field ?? 'all'"
          class="marker-tab"
          variant="ghost"
          type="button"
          :aria-pressed="activeField === field"
          @click="activeField = field"
        >
          {{ field ?? 'Semua' }}
        </Button>
        <RowHints />
      </div>
    </div>
    <ul class="shelf sliding-row">
      <li
        v-for="(item, place) in visible"
        :key="`${activeField} ${place}`"
        class="shelf-item"
      >
        <AchievementIcon :kind="trophyKind(item.rank)" />
        <div class="shelf-label">
          <h3 class="shelf-title">{{ item.name }}</h3>
          <p
            v-if="detailOf(item)"
            class="shelf-detail"
          >
            {{ detailOf(item) }}
          </p>
        </div>
      </li>
      <RowHints tag="li" />
    </ul>
    <ChoiceArrow
      v-if="fields.length"
      :choice="activeField"
      from=".marker-tab[aria-pressed='true']"
      to=".shelf-item"
    />
  </section>
</template>
