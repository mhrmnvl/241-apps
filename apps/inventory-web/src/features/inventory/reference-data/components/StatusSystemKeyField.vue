<script setup lang="ts">
import { computed } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { STATUS_NONE_VALUE } from '../schemas/referenceSchemas'
import { SYSTEM_KEY_OPTIONS } from '../types'
import type { InventoryStatus, InventoryStatusKey } from '../types'

const props = defineProps<{
  existingStatuses: InventoryStatus[]
  currentId?: string
  disabled: boolean
  locked: boolean
}>()

const takenSystemKeys = computed(() => {
  const taken = new Map<InventoryStatusKey, string>()
  for (const status of props.existingStatuses) {
    if (status.systemKey && status.id !== props.currentId) {
      taken.set(status.systemKey, status.name)
    }
  }
  return taken
})
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="systemKey"
    label="Peran dalam Alur Pinjam"
  >
    <Select
      :model-value="String(value ?? STATUS_NONE_VALUE)"
      :disabled="disabled || locked"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih peran (opsional)" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem :value="STATUS_NONE_VALUE">
          Tidak ada (status kustom)
        </SelectItem>
        <SelectItem
          v-for="opt in SYSTEM_KEY_OPTIONS"
          :key="opt.value"
          :value="opt.value"
          :disabled="takenSystemKeys.has(opt.value)"
        >
          {{ opt.label }}
          {{
            takenSystemKeys.has(opt.value)
              ? `(dipakai oleh "${takenSystemKeys.get(opt.value)}")`
              : ''
          }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <p class="text-xs text-muted-foreground">
    {{
      locked
        ? 'Peran sistem bawaan terkunci agar alur peminjaman tetap konsisten.'
        : 'Setiap peran sistem hanya boleh dipakai oleh satu status.'
    }}
  </p>
</template>
