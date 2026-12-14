<script setup lang="ts">
import { useId } from 'vue'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { RadioGroup, RadioGroupItem } from '@mts241alikhlash/ui/radio-group'
import type { SessionPerson } from '../services/gradingSheetService'

defineProps<{
  studentScope: 'all' | 'selected'
  totalSessionCount: number
  selectedStudentIds: string[]
  loadingStudents: boolean
  activePeople: SessionPerson[]
  isStudentChecked: (studentId: string) => boolean
}>()

const emit = defineEmits<{
  'update:studentScope': [value: 'all' | 'selected']
  toggleStudent: [studentId: string, checked: boolean | 'indeterminate']
  selectAll: []
  clear: []
}>()

const allStudentsId = useId()
const selectedStudentsId = useId()
</script>

<template>
  <div class="space-y-2">
    <p class="text-xs font-medium text-muted-foreground">Cakupan Siswa</p>
    <RadioGroup
      :model-value="studentScope"
      class="gap-2"
      @update:model-value="
        emit('update:studentScope', $event === 'selected' ? 'selected' : 'all')
      "
    >
      <label
        :for="allStudentsId"
        class="flex cursor-pointer items-center gap-2 rounded-md border p-2 text-sm"
      >
        <RadioGroupItem
          :id="allStudentsId"
          value="all"
        />
        <span>Semua siswa ({{ totalSessionCount }})</span>
      </label>
      <label
        :for="selectedStudentsId"
        class="flex cursor-pointer items-center gap-2 rounded-md border p-2 text-sm"
      >
        <RadioGroupItem
          :id="selectedStudentsId"
          value="selected"
        />
        <span>Pilih siswa tertentu</span>
      </label>
    </RadioGroup>

    <div
      v-if="studentScope === 'selected'"
      class="space-y-2 rounded-md border p-2"
    >
      <div class="flex items-center justify-between text-xs">
        <span class="text-muted-foreground">
          {{ selectedStudentIds.length }} dipilih
        </span>
        <div class="flex items-center gap-2">
          <button
            type="button"
            class="text-primary hover:underline"
            @click="emit('selectAll')"
          >
            Pilih semua
          </button>
          <button
            type="button"
            class="text-muted-foreground hover:underline"
            @click="emit('clear')"
          >
            Kosongkan
          </button>
        </div>
      </div>
      <p
        v-if="loadingStudents"
        class="py-2 text-xs text-muted-foreground"
      >
        Memuat daftar siswa…
      </p>
      <p
        v-else-if="activePeople.length === 0"
        class="py-2 text-xs text-muted-foreground"
      >
        Belum ada siswa yang menyelesaikan ujian ini.
      </p>
      <div
        v-else
        class="max-h-48 space-y-1.5 overflow-y-auto"
      >
        <label
          v-for="person in activePeople"
          :key="person.studentId"
          class="flex cursor-pointer items-center gap-2 rounded px-1.5 py-1 text-sm hover:bg-muted/50"
        >
          <Checkbox
            :model-value="isStudentChecked(person.studentId)"
            @update:model-value="
              emit('toggleStudent', person.studentId, $event)
            "
          />
          <span class="flex-1 truncate">
            {{ person.studentName ?? '-' }}
          </span>
          <span class="text-xs text-muted-foreground">
            {{ person.participantNumber ?? '-' }}
          </span>
        </label>
      </div>
    </div>
  </div>
</template>
