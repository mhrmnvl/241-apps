<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { Absentee, MakeupReason } from '../types'
import { MAKEUP_REASONS, reasonLabel, refusalLabel } from '../types'

defineProps<{
  absentees: Absentee[]
  loading: boolean
  loadError: string | null
  selected: Set<string>
  notes: Record<string, string>
  reasonOf: (studentId: string) => MakeupReason
}>()

const emit = defineEmits<{
  selectAll: []
  clear: []
  toggle: [studentId: string]
  setReason: [studentId: string, value: MakeupReason]
  setNote: [studentId: string, value: string]
}>()
</script>

<template>
  <Alert
    v-if="loadError"
    variant="destructive"
  >
    <AlertDescription>{{ loadError }}</AlertDescription>
  </Alert>
  <p
    v-else-if="!loading && absentees.length === 0"
    class="text-control text-muted-foreground"
  >
    Tidak ada siswa di kelas ini.
  </p>
  <template v-else>
    <div class="flex flex-wrap items-center gap-2">
      <Button
        type="button"
        variant="outline"
        @click="emit('selectAll')"
      >
        Pilih semua
      </Button>
      <Button
        type="button"
        variant="outline"
        @click="emit('clear')"
      >
        Kosongkan
      </Button>
      <span class="text-control text-muted-foreground">
        {{ selected.size }} siswa dipilih
      </span>
    </div>
    <ul class="max-h-64 divide-y overflow-y-auto rounded-md border">
      <li
        v-for="row in absentees"
        :key="row.studentId"
        class="flex items-center gap-3 p-3 text-control"
      >
        <Checkbox
          :model-value="selected.has(row.studentId)"
          :disabled="!row.eligible"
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
        <span
          v-if="!row.eligible && row.reason"
          class="text-muted-foreground"
        >
          {{ refusalLabel(row.reason) }}
        </span>
        <template v-if="selected.has(row.studentId)">
          <Select
            :model-value="reasonOf(row.studentId)"
            @update:model-value="
              emit('setReason', row.studentId, $event as MakeupReason)
            "
          >
            <SelectTrigger class="w-36">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="option in MAKEUP_REASONS"
                :key="option"
                :value="option"
              >
                {{ reasonLabel(option) }}
              </SelectItem>
            </SelectContent>
          </Select>
          <Input
            :model-value="notes[row.studentId] ?? ''"
            class="w-40"
            maxlength="200"
            placeholder="Catatan (opsional)"
            @update:model-value="
              emit('setNote', row.studentId, String($event ?? ''))
            "
          />
        </template>
      </li>
    </ul>
  </template>
</template>
