<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

defineProps<{
  disabled?: boolean
}>()
</script>

<template>
  <div class="space-y-3">
    <FloatingField
      v-slot="{ componentField }"
      name="assigneeUserId"
      label="ID Akun Pegawai (UUID)"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          class="tabular-nums"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="assigneeName"
      label="Nama Penerima"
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
      name="assigneePosition"
      label="Jabatan Penerima (Opsional)"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
