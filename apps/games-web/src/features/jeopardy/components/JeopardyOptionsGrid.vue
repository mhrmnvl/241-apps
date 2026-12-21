<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { TIMER_PRESETS } from '@/features/mystery-box/domain/types'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { JEOPARDY_ROW_PRESETS } from '../domain/types'

defineProps<{
  rowsPerColumn: number
  timerSeconds: TimerPreset
  enableDailyDouble: boolean
  shuffleQuestions: boolean
}>()

const emit = defineEmits<{
  'update:rowsPerColumn': [value: number]
  'update:timerSeconds': [value: TimerPreset]
  'update:enableDailyDouble': [value: boolean]
  'update:shuffleQuestions': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-4 sm:grid-cols-2">
      <div class="space-y-2">
        <Label>Tingkat Poin per Kategori</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="rows in JEOPARDY_ROW_PRESETS"
            :key="rows"
            type="button"
            size="sm"
            :variant="rowsPerColumn === rows ? 'default' : 'outline'"
            @click="emit('update:rowsPerColumn', rows)"
          >
            {{ rows }} baris (100–{{ rows * 100 }})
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
            {{ preset === 0 ? 'Tanpa Timer' : `${preset} detik` }}
          </Button>
        </div>
      </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-2">
      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Taruhan Ganda (2× Tersembunyi)</p>
          <p class="text-xs text-muted-foreground">
            1–2 kotak acak bernilai 2× lipat poin saat dibuka.
          </p>
        </div>
        <Switch
          :model-value="enableDailyDouble"
          @update:model-value="
            emit('update:enableDailyDouble', Boolean($event))
          "
        />
      </div>

      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Acak Urutan Soal</p>
          <p class="text-xs text-muted-foreground">
            Kocok soal di tiap kategori sebelum masuk tingkat poin.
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
