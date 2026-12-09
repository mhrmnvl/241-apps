<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import type { EmployeeRef } from '@/features/counseling/references/types'
import CaseMetaFields from './CaseMetaFields.vue'

defineProps<{
  isEditing: boolean
  studentLabel?: string
  employees: readonly EmployeeRef[]
  disabled?: boolean
}>()
</script>

<template>
  <div
    v-if="isEditing"
    class="rounded-md border bg-muted/30 px-3 py-2 text-sm"
  >
    <p class="text-xs text-muted-foreground">Santri</p>
    <p class="font-medium">{{ studentLabel || '-' }}</p>
  </div>
  <StudentPickerField
    v-else
    required
    :disabled="disabled"
  />

  <CaseMetaFields
    :employees="employees"
    :disabled="disabled"
  />

  <FloatingField
    v-slot="{ componentField }"
    name="title"
    label="Judul Kasus"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="summary"
    label="Ringkasan Kasus (Non-Sensitif)"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
        placeholder="Ringkasan umum untuk koordinasi lintas wali kelas (hindari detail rahasia sesi)"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
