<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { TIMER_PRESETS } from '@/features/mystery-box/domain/types'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { BINGO_GRID_SIZES } from '../domain/types'
import type { BingoGridSize, BingoWinMode } from '../domain/types'

defineProps<{
  gridSize: BingoGridSize
  winMode: BingoWinMode
  timerSeconds: TimerPreset
  shuffleQuestions: boolean
}>()

const emit = defineEmits<{
  'update:gridSize': [value: BingoGridSize]
  'update:winMode': [value: BingoWinMode]
  'update:timerSeconds': [value: TimerPreset]
  'update:shuffleQuestions': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-4 sm:grid-cols-3">
      <div class="space-y-2">
        <Label>Ukuran Papan</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="size in BINGO_GRID_SIZES"
            :key="size"
            type="button"
            size="sm"
            :variant="gridSize === size ? 'default' : 'outline'"
            @click="emit('update:gridSize', size)"
          >
            {{ size }}×{{ size }} ({{ size * size }} petak)
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label>Aturan Menang</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            type="button"
            size="sm"
            :variant="winMode === 'FIRST_LINE' ? 'default' : 'outline'"
            @click="emit('update:winMode', 'FIRST_LINE')"
          >
            1 Garis Menang
          </Button>
          <Button
            type="button"
            size="sm"
            :variant="winMode === 'MOST_LINES' ? 'default' : 'outline'"
            @click="emit('update:winMode', 'MOST_LINES')"
          >
            Kumpul Garis (+300)
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label>Timer per Soal</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="preset in TIMER_PRESETS"
            :key="preset"
            type="button"
            size="sm"
            :variant="timerSeconds === preset ? 'default' : 'outline'"
            @click="emit('update:timerSeconds', preset)"
          >
            {{ preset === 0 ? 'Off' : `${preset}d` }}
          </Button>
        </div>
      </div>
    </div>

    <div
      class="flex items-center justify-between rounded-lg border border-border p-3"
    >
      <div>
        <p class="text-sm font-medium">Acak Urutan Soal</p>
        <p class="text-xs text-muted-foreground">
          Kocok soal di seluruh petak sebelum permainan dimulai.
        </p>
      </div>
      <Switch
        :model-value="shuffleQuestions"
        @update:model-value="emit('update:shuffleQuestions', Boolean($event))"
      />
    </div>
  </div>
</template>
