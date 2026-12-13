<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import type { CandidateStudent } from '../services/examEventService'

defineProps<{
  available: CandidateStudent[]
  picked: Set<string>
  saving: boolean
}>()

const emit = defineEmits<{
  toggle: [studentId: string]
  assign: []
}>()
</script>

<template>
  <div class="space-y-3 rounded-md border p-4">
    <p class="text-control font-medium">Siswa belum berkursi</p>
    <p
      v-if="available.length === 0"
      class="text-control text-muted-foreground"
    >
      Semua siswa semester ini sudah mendapat kursi.
    </p>
    <template v-else>
      <ul class="max-h-64 divide-y overflow-y-auto rounded-md border">
        <li
          v-for="row in available"
          :key="row.studentId"
          class="flex items-center gap-3 p-3 text-control"
        >
          <Checkbox
            :model-value="picked.has(row.studentId)"
            :aria-label="`Pilih ${row.name ?? row.nis ?? 'siswa'}`"
            @update:model-value="emit('toggle', row.studentId)"
          />
          <span class="min-w-0 flex-1">
            {{ row.name ?? 'Siswa tidak ditemukan' }}
            <span
              v-if="row.nis"
              class="text-muted-foreground"
            >
              · {{ row.nis }}
            </span>
          </span>
          <span class="text-muted-foreground">
            {{ row.classroomName ?? '-' }}
          </span>
        </li>
      </ul>
      <div class="flex items-center justify-between gap-2">
        <span class="text-control text-muted-foreground">
          {{ picked.size }} siswa dipilih
        </span>
        <Button
          :disabled="picked.size === 0 || saving"
          @click="emit('assign')"
        >
          Beri Kursi
        </Button>
      </div>
    </template>
  </div>
</template>
