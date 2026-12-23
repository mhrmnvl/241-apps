<script setup lang="ts">
import { Check } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { EmployeeLookupItem } from '../types'

defineProps<{
  employees: EmployeeLookupItem[]
  disabled?: boolean
}>()

const emit = defineEmits<{
  select: [employee: EmployeeLookupItem]
}>()
</script>

<template>
  <p
    v-if="employees.length === 0"
    class="text-control text-muted-foreground"
  >
    Tidak ada data pegawai yang cocok.
  </p>
  <div
    v-else
    class="max-h-48 space-y-1 overflow-y-auto"
  >
    <div
      v-for="emp in employees"
      :key="emp.id"
      class="flex items-center justify-between gap-2 rounded-md border bg-background px-2 py-1.5"
    >
      <div class="min-w-0">
        <p class="truncate text-control font-medium text-foreground">
          {{ emp.name }}
        </p>
        <p class="truncate text-control text-muted-foreground tabular-nums">
          {{ emp.positions.join(', ') || 'Pegawai' }}
          {{ emp.nip ? `· NIP ${emp.nip}` : '' }}
        </p>
      </div>
      <Button
        type="button"
        size="xs"
        variant="outline"
        :disabled="disabled"
        :data-testid="`directory-select-employee-${emp.id}`"
        @click="emit('select', emp)"
      >
        <Check aria-hidden="true" />
        Sisipkan
      </Button>
    </div>
  </div>
</template>
