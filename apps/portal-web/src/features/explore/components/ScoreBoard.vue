<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'

const emit = defineEmits<{ done: [] }>()

const POINTS_FOR_STAMP = 10
const teams = ref([
  { name: 'Tim biru', points: 0 },
  { name: 'Tim kuning', points: 0 },
])
const total = computed(() =>
  teams.value.reduce((sum, { points }) => sum + points, 0),
)

function add(index: number, points: number) {
  const team = teams.value[index]
  if (!team || team.points + points < 0) return
  team.points += points
  if (points > 0 && total.value === POINTS_FOR_STAMP) emit('done')
}

function reset() {
  for (const team of teams.value) team.points = 0
}
</script>

<template>
  <ToolCard title="Papan skor">
    <div class="scores">
      <div
        v-for="(team, index) in teams"
        :key="index"
        class="score"
      >
        <TextField
          v-model="team.name"
          :label="`Nama tim ${index + 1}`"
          maxlength="16"
          autocomplete="off"
        />
        <button
          type="button"
          class="score-points"
          :aria-label="`Tambah satu untuk ${team.name}, sekarang ${team.points}`"
          @click="add(index, 1)"
        >
          {{ team.points }}
        </button>
        <Button
          variant="ghost"
          class="w-full"
          type="button"
          :disabled="team.points === 0"
          :aria-label="`Kurangi satu dari ${team.name}`"
          @click="add(index, -1)"
        >
          Kurangi
        </Button>
      </div>
    </div>
    <p class="tool-note">Sentuh angkanya untuk menambah.</p>
    <Button
      variant="outline"
      type="button"
      :disabled="total === 0"
      @click="reset"
    >
      Mulai dari nol
    </Button>
  </ToolCard>
</template>
