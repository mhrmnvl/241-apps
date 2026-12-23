<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Input } from '@mts241alikhlash/ui/input'
import type { EmployeeLookupItem, SelectedEmployeeEntry } from '../types'

defineProps<{
  employees: EmployeeLookupItem[]
  selectedEmployees: Record<string, SelectedEmployeeEntry>
  selectedCount: number
  disabled?: boolean
}>()

const emit = defineEmits<{
  toggle: [employee: EmployeeLookupItem]
  'update-role': [id: string, value: string | number]
  apply: []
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
    class="max-h-56 space-y-1.5 overflow-y-auto"
  >
    <div
      v-for="emp in employees"
      :key="emp.id"
      class="space-y-1.5 rounded-md border bg-background px-2 py-1.5"
    >
      <label class="flex cursor-pointer items-center gap-2">
        <Checkbox
          :model-value="Boolean(selectedEmployees[emp.id])"
          :disabled="disabled"
          :data-testid="`directory-employee-toggle-${emp.id}`"
          @update:model-value="() => emit('toggle', emp)"
        />
        <div class="min-w-0 flex-1">
          <p class="truncate text-control font-medium text-foreground">
            {{ emp.name }}
          </p>
          <p class="truncate text-control text-muted-foreground">
            {{ emp.positions.join(', ') || 'Pegawai' }}
          </p>
        </div>
      </label>
      <Input
        v-if="selectedEmployees[emp.id]"
        :model-value="selectedEmployees[emp.id]?.role ?? ''"
        placeholder="Tugas / Jabatan di kepanitiaan (opsional)"
        :disabled="disabled"
        :data-testid="`directory-employee-role-${emp.id}`"
        @update:model-value="(val) => emit('update-role', emp.id, val)"
      />
    </div>
  </div>

  <div class="flex items-center justify-between gap-2 pt-1">
    <span class="text-control text-muted-foreground">
      {{ selectedCount }} pegawai dipilih
    </span>
    <Button
      type="button"
      size="xs"
      :disabled="disabled || selectedCount === 0"
      data-testid="directory-apply-employees-button"
      @click="emit('apply')"
    >
      Sisipkan Tabel Pegawai
    </Button>
  </div>
</template>
