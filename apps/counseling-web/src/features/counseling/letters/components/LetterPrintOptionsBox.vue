<script setup lang="ts">
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField } from '@mts241alikhlash/ui/form'
import { Label } from '@mts241alikhlash/ui/label'

defineProps<{
  disabled?: boolean
}>()
</script>

<template>
  <div
    class="grid gap-3 rounded-md border bg-muted/20 p-4 sm:grid-cols-2 lg:grid-cols-4"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="includeStudentSignature"
      label="TTD Santri"
      hide-label
    >
      <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
        <Checkbox
          :model-value="Boolean(value)"
          :disabled="disabled"
          @update:model-value="handleChange(Boolean($event))"
        />
        <span>Sertakan kolom tanda tangan santri</span>
      </Label>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="includeParentSignature"
      label="TTD Orang Tua"
      hide-label
    >
      <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
        <Checkbox
          :model-value="Boolean(value)"
          :disabled="disabled"
          @update:model-value="handleChange(Boolean($event))"
        />
        <span>Sertakan kolom tanda tangan orang tua/wali</span>
      </Label>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="useDigitalSignature"
      label="TTD Digital"
      hide-label
    >
      <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
        <Checkbox
          :model-value="Boolean(value)"
          :disabled="disabled"
          @update:model-value="handleChange(Boolean($event))"
        />
        <span>Tampilkan gambar TTD digital pejabat</span>
      </Label>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="useDigitalStamp"
      label="Stempel Digital"
      hide-label
    >
      <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
        <Checkbox
          :model-value="Boolean(value)"
          :disabled="disabled"
          @update:model-value="handleChange(Boolean($event))"
        />
        <span>Tampilkan stempel madrasah digital</span>
      </Label>
    </FloatingField>
  </div>
</template>
