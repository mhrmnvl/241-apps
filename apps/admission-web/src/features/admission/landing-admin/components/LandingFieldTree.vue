<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { LandingImageRef } from '../../landing/types'
import type { LandingField } from '../data/landingFormConfig'
import { isLandingRecord } from '../domain/landingFormTree'
import type { LandingJson, LandingRecord } from '../types'
import LandingImageField from './LandingImageField.vue'
import LandingRepeaterField from './LandingRepeaterField.vue'

const props = defineProps<{
  fields: LandingField[]
  state: LandingRecord
  prefix?: string
  errors: Record<string, string>
  disabled?: boolean
}>()

const emit = defineEmits<{
  update: [path: string, value: LandingJson]
}>()

function fieldPath(name: string): string {
  return props.prefix ? `${props.prefix}.${name}` : name
}

function asString(value: LandingJson): string {
  return typeof value === 'string' ? value : ''
}

function asJoined(value: LandingJson, sep: string): string {
  if (!Array.isArray(value)) return ''
  return value
    .filter((item): item is string => typeof item === 'string')
    .join(sep)
}

function asImageRef(value: LandingJson): LandingImageRef | null {
  if (!isLandingRecord(value)) return null
  if (typeof value.imageId === 'string') return { imageId: value.imageId }
  if (typeof value.src === 'string') return { src: value.src }
  return null
}

function asRecord(value: LandingJson): LandingRecord {
  return isLandingRecord(value) ? value : {}
}

function updateText(
  name: string,
  value: string | number,
  optional?: boolean,
): void {
  const text = String(value)
  emit('update', fieldPath(name), optional && !text.trim() ? null : text)
}

function updateSplit(name: string, value: string | number, sep: string): void {
  const parts = String(value)
    .split(sep)
    .map((part) => part.trim())
    .filter((part) => part.length > 0)
  emit('update', fieldPath(name), parts)
}
</script>

<template>
  <div class="space-y-4">
    <template
      v-for="field in fields"
      :key="field.name"
    >
      <FloatingLabelField
        v-if="field.kind === 'text'"
        :label="field.label"
        :required="!field.optional"
        :floating="asString(state[field.name]).length > 0"
        :error="errors[fieldPath(field.name)]"
        class="admission-field"
      >
        <Textarea
          v-if="field.multiline"
          :model-value="asString(state[field.name])"
          :maxlength="field.max"
          :disabled="disabled"
          rows="3"
          @update:model-value="updateText(field.name, $event, field.optional)"
        />
        <Input
          v-else
          :model-value="asString(state[field.name])"
          :maxlength="field.max"
          :disabled="disabled"
          @update:model-value="updateText(field.name, $event, field.optional)"
        />
      </FloatingLabelField>

      <FloatingLabelField
        v-else-if="field.kind === 'lines'"
        :label="field.label"
        required
        :floating="asJoined(state[field.name], '\n').length > 0"
        :error="errors[fieldPath(field.name)]"
        class="admission-field"
      >
        <Textarea
          :model-value="asJoined(state[field.name], '\n')"
          :disabled="disabled"
          :rows="field.maxLines"
          @update:model-value="updateSplit(field.name, $event, '\n')"
        />
      </FloatingLabelField>

      <FloatingLabelField
        v-else-if="field.kind === 'tags'"
        :label="`${field.label} (pisahkan dengan koma)`"
        :floating="asJoined(state[field.name], ', ').length > 0"
        :error="errors[fieldPath(field.name)]"
        class="admission-field"
      >
        <Input
          :model-value="asJoined(state[field.name], ', ')"
          :disabled="disabled"
          @update:model-value="updateSplit(field.name, $event, ',')"
        />
      </FloatingLabelField>

      <LandingImageField
        v-else-if="field.kind === 'image'"
        :model-value="asImageRef(state[field.name])"
        :label="field.label"
        :purpose="field.purpose"
        :optional="field.optional"
        :built-in="field.builtIn"
        :disabled="disabled"
        :error="errors[fieldPath(field.name)]"
        @update:model-value="emit('update', fieldPath(field.name), $event)"
      />

      <div
        v-else-if="field.kind === 'group'"
        class="space-y-3 rounded-lg border p-4"
      >
        <p class="text-sm font-semibold">{{ field.label }}</p>
        <LandingFieldTree
          :fields="field.fields"
          :state="asRecord(state[field.name])"
          :prefix="fieldPath(field.name)"
          :errors="errors"
          :disabled="disabled"
          @update="(path, val) => emit('update', path, val)"
        />
      </div>

      <LandingRepeaterField
        v-else
        :field="field"
        :prefix="prefix ?? ''"
        :items="state[field.name]"
        :errors="errors"
        :disabled="disabled"
        @update="(path, val) => emit('update', path, val)"
      />
    </template>
  </div>
</template>
