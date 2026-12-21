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
import type { ExamPackageItemView } from '../types'

defineProps<{
  type: ExamPackageItemView['type']
}>()
</script>

<template>
  <FloatingField
    v-if="type === 'TRUE_FALSE'"
    v-slot="{ value, handleChange }"
    name="answerValue"
    label="Kunci Pengganti"
    required
  >
    <Select
      :model-value="value === 'false' ? 'false' : 'true'"
      @update:model-value="handleChange($event === 'false' ? 'false' : 'true')"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="true">Benar</SelectItem>
        <SelectItem value="false">Salah</SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
  <FloatingField
    v-else-if="type === 'MULTIPLE_CHOICE'"
    v-slot="{ componentField }"
    name="answerKey"
    label="Kunci Pengganti"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        maxlength="1"
      />
    </FormControl>
  </FloatingField>
  <FloatingField
    v-else-if="type === 'MULTIPLE_RESPONSE'"
    v-slot="{ componentField }"
    name="answerKeys"
    label="Kunci Pengganti (Pisahkan Koma)"
    required
  >
    <FormControl>
      <Input v-bind="componentField" />
    </FormControl>
  </FloatingField>
  <FloatingField
    v-else-if="type === 'SHORT_ANSWER'"
    v-slot="{ componentField }"
    name="acceptedText"
    label="Jawaban Diterima (Pisahkan Koma)"
    required
  >
    <FormControl>
      <Input v-bind="componentField" />
    </FormControl>
  </FloatingField>
  <FloatingField
    v-else
    v-slot="{ componentField }"
    name="essayGuide"
    label="Panduan Penilaian"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
      />
    </FormControl>
  </FloatingField>
</template>
