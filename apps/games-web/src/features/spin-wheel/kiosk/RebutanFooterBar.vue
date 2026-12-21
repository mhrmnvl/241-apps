<script setup lang="ts">
import { Sparkles, X } from '@lucide/vue'
import type { TeamState } from '@/features/mystery-box/domain/types'

defineProps<{
  teams: TeamState[]
  points: number
}>()

const emit = defineEmits<{
  pickTeam: [teamId: string]
  pickNone: []
}>()
</script>

<template>
  <div class="flex w-full flex-col items-center gap-3">
    <p
      class="inline-flex items-center gap-1.5 text-sm font-bold uppercase tracking-wider text-amber-300"
    >
      <Sparkles class="size-4" />
      Pilih Kelompok yang Menjawab Benar (+{{ points }})
    </p>
    <div class="flex flex-wrap justify-center gap-3">
      <button
        v-for="team in teams"
        :key="team.id"
        type="button"
        :data-testid="`rebutan-win-${team.id}`"
        class="arcade-btn rounded-2xl bg-gradient-to-b from-emerald-500 to-emerald-700 px-5 py-3 text-lg font-extrabold text-white"
        @click="emit('pickTeam', team.id)"
      >
        {{ team.name }} (+{{ points }})
      </button>
      <button
        type="button"
        data-testid="rebutan-none-btn"
        class="arcade-btn inline-flex items-center gap-1.5 rounded-2xl bg-gradient-to-b from-rose-500 to-rose-700 px-5 py-3 text-lg font-extrabold text-white"
        @click="emit('pickNone')"
      >
        <X class="size-5" />
        Tidak Ada (0)
      </button>
    </div>
  </div>
</template>
