<script setup lang="ts">
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'

const props = defineProps<{
  teams: string[]
}>()

const emit = defineEmits<{
  'update:teams': [teams: string[]]
}>()

function updateName(index: number, value: string): void {
  const next = props.teams.map((name, idx) => (idx === index ? value : name))
  emit('update:teams', next)
}

function addTeam(): void {
  if (props.teams.length >= 4) return
  const letter = String.fromCharCode(65 + props.teams.length)
  emit('update:teams', [...props.teams, `Tim ${letter}`])
}

function removeTeam(index: number): void {
  if (props.teams.length <= 2) return
  emit(
    'update:teams',
    props.teams.filter((_, idx) => idx !== index),
  )
}
</script>

<template>
  <div class="space-y-3">
    <div class="flex items-center justify-between gap-2">
      <Label>Daftar Kelompok (2–4 Tim)</Label>
      <Button
        type="button"
        variant="outline"
        size="sm"
        data-testid="add-team-btn"
        :disabled="teams.length >= 4"
        @click="addTeam"
      >
        <Plus class="size-4" />
        Tambah Tim
      </Button>
    </div>

    <div class="grid gap-3 sm:grid-cols-2">
      <div
        v-for="(teamName, idx) in teams"
        :key="idx"
        class="flex items-center gap-2"
      >
        <Input
          :model-value="teamName"
          data-testid="team-name-input"
          :placeholder="`Tim ${idx + 1}`"
          @update:model-value="updateName(idx, String($event))"
        />
        <Button
          v-if="teams.length > 2"
          type="button"
          variant="ghost"
          size="icon"
          aria-label="Hapus tim"
          @click="removeTeam(idx)"
        >
          <Trash2 class="size-4 text-destructive" />
        </Button>
      </div>
    </div>
  </div>
</template>
