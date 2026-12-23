<script setup lang="ts">
import { Check } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { StudentLookupItem } from '../types'

defineProps<{
  students: StudentLookupItem[]
  disabled?: boolean
}>()

const emit = defineEmits<{
  select: [student: StudentLookupItem]
}>()
</script>

<template>
  <p
    v-if="students.length === 0"
    class="text-control text-muted-foreground"
  >
    Tidak ada data santri yang cocok.
  </p>
  <div
    v-else
    class="max-h-48 space-y-1 overflow-y-auto"
  >
    <div
      v-for="student in students"
      :key="student.id"
      class="flex items-center justify-between gap-2 rounded-md border bg-background px-2 py-1.5"
    >
      <div class="min-w-0">
        <p class="truncate text-control font-medium text-foreground">
          {{ student.name }}
        </p>
        <p class="truncate text-control text-muted-foreground tabular-nums">
          NIS {{ student.nis }} · NISN {{ student.nisn }}
          {{ student.classroomName ? `· ${student.classroomName}` : '' }}
        </p>
      </div>
      <Button
        type="button"
        size="xs"
        variant="outline"
        :disabled="disabled"
        :data-testid="`directory-select-student-${student.id}`"
        @click="emit('select', student)"
      >
        <Check aria-hidden="true" />
        Sisipkan
      </Button>
    </div>
  </div>
</template>
