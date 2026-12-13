<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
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
  fieldId: string
  type: ExamPackageItemView['type']
  answerKey: string
  answerKeys: string
  answerValue: 'true' | 'false'
  acceptedText: string
  essayGuide: string
}>()

const emit = defineEmits<{
  'update:answerKey': [value: string]
  'update:answerKeys': [value: string]
  'update:answerValue': [value: 'true' | 'false']
  'update:acceptedText': [value: string]
  'update:essayGuide': [value: string]
}>()
</script>

<template>
  <FloatingLabelField
    v-if="type === 'TRUE_FALSE'"
    label="Kunci pengganti"
    :for="`${fieldId}-bool`"
    floating
  >
    <Select
      :model-value="answerValue"
      @update:model-value="
        emit('update:answerValue', $event === 'false' ? 'false' : 'true')
      "
    >
      <SelectTrigger
        :id="`${fieldId}-bool`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="true">Benar</SelectItem>
        <SelectItem value="false">Salah</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
  <FloatingLabelField
    v-else-if="type === 'MULTIPLE_CHOICE'"
    label="Kunci pengganti"
    :for="`${fieldId}-key`"
    floating
  >
    <Input
      :id="`${fieldId}-key`"
      :model-value="answerKey"
      maxlength="1"
      @update:model-value="emit('update:answerKey', String($event ?? ''))"
    />
  </FloatingLabelField>
  <FloatingLabelField
    v-else-if="type === 'MULTIPLE_RESPONSE'"
    label="Kunci pengganti (pisahkan dengan koma)"
    :for="`${fieldId}-keys`"
    floating
  >
    <Input
      :id="`${fieldId}-keys`"
      :model-value="answerKeys"
      @update:model-value="emit('update:answerKeys', String($event ?? ''))"
    />
  </FloatingLabelField>
  <FloatingLabelField
    v-else-if="type === 'SHORT_ANSWER'"
    label="Jawaban diterima (pisahkan dengan koma)"
    :for="`${fieldId}-accepted`"
    floating
  >
    <Input
      :id="`${fieldId}-accepted`"
      :model-value="acceptedText"
      @update:model-value="emit('update:acceptedText', String($event ?? ''))"
    />
  </FloatingLabelField>
  <FloatingLabelField
    v-else
    label="Panduan penilaian"
    :for="`${fieldId}-guide`"
    floating
  >
    <Textarea
      :id="`${fieldId}-guide`"
      :model-value="essayGuide"
      rows="3"
      @update:model-value="emit('update:essayGuide', String($event ?? ''))"
    />
  </FloatingLabelField>
</template>
