<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { TIMER_PRESETS } from '../domain/types'
import type { TimerPreset } from '../domain/types'

const QUESTION_LIMITS: readonly (number | null)[] = [null, 8, 12, 16, 20]

defineProps<{
  questionLimit: number | null
  basePointsText: string
  timerSeconds: TimerPreset
  enableSurprises: boolean
  shuffleBoxes: boolean
}>()

const emit = defineEmits<{
  'update:questionLimit': [value: number | null]
  'update:basePointsText': [value: string]
  'update:timerSeconds': [value: TimerPreset]
  'update:enableSurprises': [value: boolean]
  'update:shuffleBoxes': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-4 sm:grid-cols-2">
      <div class="space-y-2">
        <Label>Jumlah Soal Dimainkan</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="limit in QUESTION_LIMITS"
            :key="String(limit)"
            type="button"
            size="sm"
            :variant="questionLimit === limit ? 'default' : 'outline'"
            @click="emit('update:questionLimit', limit)"
          >
            {{ limit === null ? 'Semua' : `${limit} soal` }}
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label for="base-points">Poin Dasar Soal Benar</Label>
        <Input
          id="base-points"
          :model-value="basePointsText"
          inputmode="numeric"
          @update:model-value="emit('update:basePointsText', String($event))"
        />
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
          {{ preset === 0 ? 'Tanpa Timer' : `${preset} detik` }}
        </Button>
      </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-2">
      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Kartu Kejutan</p>
          <p class="text-xs text-muted-foreground">
            Tambahkan kotak Bonus, Bom, dan Tukar Skor.
          </p>
        </div>
        <Switch
          :model-value="enableSurprises"
          @update:model-value="emit('update:enableSurprises', Boolean($event))"
        />
      </div>

      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Acak Urutan Kotak</p>
          <p class="text-xs text-muted-foreground">
            Kocok posisi soal pada nomor kotak.
          </p>
        </div>
        <Switch
          :model-value="shuffleBoxes"
          @update:model-value="emit('update:shuffleBoxes', Boolean($event))"
        />
      </div>
    </div>
  </div>
</template>
