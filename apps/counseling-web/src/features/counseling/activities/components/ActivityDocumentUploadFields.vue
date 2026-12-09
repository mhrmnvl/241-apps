<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { ACTIVITY_DOC_TYPE_LABELS } from '@/shared/labels'
import type { ActivityDocType } from '../types'

defineProps<{
  disabled?: boolean
}>()

const docTypeOptions: readonly ActivityDocType[] = [
  'PROPOSAL',
  'RUNDOWN',
  'ATTENDANCE_LIST',
  'MATERIAL',
  'RAB',
  'LPJ',
  'PHOTO',
  'LETTER',
  'OTHER',
]
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="docType"
      label="Jenis Dokumen"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih jenis dokumen" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in docTypeOptions"
            :key="opt"
            :value="opt"
          >
            {{ ACTIVITY_DOC_TYPE_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="title"
      label="Judul Dokumen"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          name="title"
          maxlength="200"
          placeholder="Contoh: Proposal LDKS 2026"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="notes"
    label="Catatan Dokumen"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        name="notes"
        rows="2"
        maxlength="300"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
