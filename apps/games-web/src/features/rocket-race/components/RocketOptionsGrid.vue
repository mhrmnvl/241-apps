<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { TIMER_PRESETS } from '@/features/mystery-box/domain/types'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { ROCKET_TARGET_PRESETS } from '../domain/types'
import type { RocketMode } from '../domain/types'

defineProps<{
  mode: RocketMode
  targetSteps: number
  timerSeconds: TimerPreset
  turboStreak: boolean
  shuffleQuestions: boolean
}>()

const emit = defineEmits<{
  'update:mode': [value: RocketMode]
  'update:targetSteps': [value: number]
  'update:timerSeconds': [value: TimerPreset]
  'update:turboStreak': [value: boolean]
  'update:shuffleQuestions': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-4 sm:grid-cols-3">
      <div class="space-y-2">
        <Label>Mode Bermain</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            type="button"
            size="sm"
            :variant="mode === 'TURN' ? 'default' : 'outline'"
            @click="emit('update:mode', 'TURN')"
          >
            Giliran
          </Button>
          <Button
            type="button"
            size="sm"
            :variant="mode === 'REBUTAN' ? 'default' : 'outline'"
            @click="emit('update:mode', 'REBUTAN')"
          >
            Rebutan
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label>Jarak Garis Finis</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="steps in ROCKET_TARGET_PRESETS"
            :key="steps"
            type="button"
            size="sm"
            :variant="targetSteps === steps ? 'default' : 'outline'"
            @click="emit('update:targetSteps', steps)"
          >
            {{ steps }} langkah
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

    <div class="grid gap-4 sm:grid-cols-2">
      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Turbo Streak (+2 Langkah)</p>
          <p class="text-xs text-muted-foreground">
            Benar 2 kali beruntun membuat roket melaju 2 langkah sekaligus.
          </p>
        </div>
        <Switch
          :model-value="turboStreak"
          @update:model-value="emit('update:turboStreak', Boolean($event))"
        />
      </div>

      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Acak Urutan Soal</p>
          <p class="text-xs text-muted-foreground">
            Kocok soal setiap balapan baru dimulai.
          </p>
        </div>
        <Switch
          :model-value="shuffleQuestions"
          @update:model-value="emit('update:shuffleQuestions', Boolean($event))"
        />
      </div>
    </div>
  </div>
</template>
