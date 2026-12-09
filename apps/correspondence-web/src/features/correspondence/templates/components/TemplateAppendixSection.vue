<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import type { PlaceholderItem } from '../config/placeholders'
import RichTextEditor from './RichTextEditor.vue'

defineProps<{
  placeholders: readonly PlaceholderItem[]
  disabled?: boolean
}>()

const appendixHtml = defineModel<string>('appendixHtml', { default: '' })
</script>

<template>
  <div class="space-y-3 rounded-md border p-3">
    <FloatingField
      v-slot="{ componentField }"
      name="appendixTitle"
      label="Judul Halaman Lampiran"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <div class="space-y-2">
      <Label>Isi Lampiran Default</Label>
      <RichTextEditor
        v-model="appendixHtml"
        label="Isi Lampiran Default"
        :placeholders="placeholders"
        :disabled="disabled"
      />
    </div>
  </div>
</template>
