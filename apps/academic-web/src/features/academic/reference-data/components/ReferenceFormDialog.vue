<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Switch } from '@mts241alikhlash/ui/switch'
import {
  buildInitialValues,
  buildReferenceSchema,
  omitReadOnlyOnEditFields,
  toReferenceFormValues,
} from '../schemas/buildReferenceSchema'
import type {
  ReferenceFieldDescriptor,
  ReferenceFormValues,
  ReferenceRecord,
} from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editing: ReferenceRecord | null
    singularLabel: string
    fields: readonly ReferenceFieldDescriptor[]
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  {
    submitting: false,
    errorMessage: null,
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: ReferenceFormValues]
}>()

const { values, handleSubmit, resetForm, setFieldValue } = useForm({
  validationSchema: buildReferenceSchema(props.fields),
  initialValues: buildInitialValues(props.fields),
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: buildInitialValues(props.fields, editing),
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((submitted) => {
  const normalized = toReferenceFormValues(props.fields, submitted)
  const payload = props.editing
    ? omitReadOnlyOnEditFields(props.fields, normalized)
    : normalized
  emit('submit', payload)
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? `Ubah ${singularLabel}` : `Tambah ${singularLabel}`"
    :description="`Lengkapi informasi ${singularLabel.toLowerCase()} di bawah ini.`"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <template
      v-for="field in fields"
      :key="field.key"
    >
      <FloatingField
        v-if="field.kind === 'text' && field.options"
        v-slot="{ value, handleChange }"
        :name="field.key"
        :label="field.label"
        :required="field.required"
      >
        <Select
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="submitting"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue :placeholder="field.placeholder" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in field.options"
              :key="option.value"
              :value="option.value"
            >
              {{ option.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <FloatingField
        v-else-if="field.kind === 'text'"
        v-slot="{ componentField }"
        :name="field.key"
        :label="field.label"
        :required="field.required"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :placeholder="field.placeholder ?? ''"
            :maxlength="field.maxLength"
            :disabled="
              submitting || (Boolean(editing) && Boolean(field.readOnlyOnEdit))
            "
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-else-if="field.kind === 'number'"
        v-slot="{ componentField }"
        :name="field.key"
        :label="field.label"
        :required="field.required"
      >
        <FormControl>
          <Input
            type="number"
            v-bind="componentField"
            :min="field.min"
            :max="field.max"
            :placeholder="field.placeholder ?? ''"
            :disabled="submitting"
          />
        </FormControl>
        <p
          v-if="field.hint"
          class="mt-1 text-xs text-muted-foreground"
        >
          {{ field.hint }}
        </p>
      </FloatingField>

      <div
        v-else
        class="flex items-center justify-between rounded-md border px-3 py-2"
      >
        <Label :for="`reference-field-${field.key}`">
          {{ field.label }}
        </Label>
        <Switch
          :id="`reference-field-${field.key}`"
          :model-value="Boolean(values[field.key])"
          :disabled="submitting"
          @update:model-value="(val: boolean) => setFieldValue(field.key, val)"
        />
      </div>
    </template>
  </FormDialog>
</template>
