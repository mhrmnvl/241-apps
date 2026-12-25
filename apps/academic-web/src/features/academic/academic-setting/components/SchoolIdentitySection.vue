<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  name: string
  address: string
  isSaving: boolean
  canEdit?: boolean
}>()

defineEmits<{
  'update:name': [value: string]
  'update:address': [value: string]
}>()
</script>

<template>
  <div class="max-w-3xl space-y-4">
    <p class="text-muted-foreground">
      Dicetak pada kop rapor dan dokumen resmi lainnya. Setiap baris dicetak
      sebagai satu baris, alamat berada di bawah nama madrasah.
    </p>

    <FloatingLabelField
      label="Nama Madrasah"
      for="school-name"
      floating
    >
      <Textarea
        id="school-name"
        rows="2"
        maxlength="150"
        :model-value="name"
        :disabled="isSaving || !canEdit"
        @update:model-value="$emit('update:name', String($event))"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Alamat"
      for="school-address"
      floating
    >
      <Textarea
        id="school-address"
        rows="3"
        maxlength="400"
        :model-value="address"
        :disabled="isSaving || !canEdit"
        @update:model-value="$emit('update:address', String($event))"
      />
    </FloatingLabelField>
  </div>
</template>
