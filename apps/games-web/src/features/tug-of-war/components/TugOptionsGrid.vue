<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { TIMER_PRESETS } from '@/features/mystery-box/domain/types'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { TUG_TARGET_PRESETS } from '../domain/types'
import type { TugMode } from '../domain/types'

defineProps<{
  leftTeamName: string
  rightTeamName: string
  mode: TugMode
  targetPulls: number
  timerSeconds: TimerPreset
  shuffleQuestions: boolean
}>()

const emit = defineEmits<{
  'update:leftTeamName': [value: string]
  'update:rightTeamName': [value: string]
  'update:mode': [value: TugMode]
  'update:targetPulls': [value: number]
  'update:timerSeconds': [value: TimerPreset]
  'update:shuffleQuestions': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-4 sm:grid-cols-2">
      <div class="space-y-2">
        <Label for="left-team">Nama Kubu Kiri</Label>
        <Input
          id="left-team"
          :model-value="leftTeamName"
          @update:model-value="emit('update:leftTeamName', String($event))"
        />
      </div>
      <div class="space-y-2">
        <Label for="right-team">Nama Kubu Kanan</Label>
        <Input
          id="right-team"
          :model-value="rightTeamName"
          @update:model-value="emit('update:rightTeamName', String($event))"
        />
      </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-3">
      <div class="space-y-2">
        <Label>Mode Bermain</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            type="button"
            size="sm"
            :variant="mode === 'REBUTAN' ? 'default' : 'outline'"
            @click="emit('update:mode', 'REBUTAN')"
          >
            Rebutan
          </Button>
          <Button
            type="button"
            size="sm"
            :variant="mode === 'TURN' ? 'default' : 'outline'"
            @click="emit('update:mode', 'TURN')"
          >
            Giliran
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label>Tarikan untuk Menang</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="pulls in TUG_TARGET_PRESETS"
            :key="pulls"
            type="button"
            size="sm"
            :variant="targetPulls === pulls ? 'default' : 'outline'"
            @click="emit('update:targetPulls', pulls)"
          >
            {{ pulls }} tarikan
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
          Kocok soal setiap pertandingan tarik tambang baru.
        </p>
      </div>
      <Switch
        :model-value="shuffleQuestions"
        @update:model-value="emit('update:shuffleQuestions', Boolean($event))"
      />
    </div>
  </div>
</template>
