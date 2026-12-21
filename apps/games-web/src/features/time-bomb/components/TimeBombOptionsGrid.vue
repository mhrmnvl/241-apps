<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { BOMB_FUSE_PRESETS } from '../domain/types'
import type { BombFusePreset } from '../domain/types'

const ROUND_OPTIONS: readonly (number | null)[] = [3, 5, 7, null]
const PENALTY_OPTIONS = [0, 50, 100] as const

defineProps<{
  totalRounds: number | null
  fuseSeconds: BombFusePreset
  secretFuse: boolean
  bombPenalty: number
  shuffleQuestions: boolean
}>()

const emit = defineEmits<{
  'update:totalRounds': [value: number | null]
  'update:fuseSeconds': [value: BombFusePreset]
  'update:secretFuse': [value: boolean]
  'update:bombPenalty': [value: number]
  'update:shuffleQuestions': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-4 sm:grid-cols-3">
      <div class="space-y-2">
        <Label>Jumlah Ronde</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="r in ROUND_OPTIONS"
            :key="String(r)"
            type="button"
            size="sm"
            :variant="totalRounds === r ? 'default' : 'outline'"
            @click="emit('update:totalRounds', r)"
          >
            {{ r === null ? 'Sampai Habis' : `${r} ronde` }}
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label>Durasi Sumbu</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="sec in BOMB_FUSE_PRESETS"
            :key="sec"
            type="button"
            size="sm"
            :variant="fuseSeconds === sec ? 'default' : 'outline'"
            @click="emit('update:fuseSeconds', sec)"
          >
            {{ sec }}d
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        <Label>Penalti Meledak</Label>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="pen in PENALTY_OPTIONS"
            :key="pen"
            type="button"
            size="sm"
            :variant="bombPenalty === pen ? 'default' : 'outline'"
            @click="emit('update:bombPenalty', pen)"
          >
            {{ pen === 0 ? 'Tanpa Penalti' : `-${pen}` }}
          </Button>
        </div>
      </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-2">
      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Mode Sumbu Rahasia</p>
          <p class="text-xs text-muted-foreground">
            Sembunyikan sisa detik &amp; acak waktu ledak agar makin tegang.
          </p>
        </div>
        <Switch
          :model-value="secretFuse"
          @update:model-value="emit('update:secretFuse', Boolean($event))"
        />
      </div>

      <div
        class="flex items-center justify-between rounded-lg border border-border p-3"
      >
        <div>
          <p class="text-sm font-medium">Acak Urutan Soal</p>
          <p class="text-xs text-muted-foreground">
            Kocok soal setiap sesi baru dimulai.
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
