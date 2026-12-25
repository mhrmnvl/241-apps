<script setup lang="ts">
import { computed, inject, provide } from 'vue'
import { FORM_CONTEXT_KEY, FORM_FIELD_CONTEXT_KEY } from './injectionKeys'
import type { FormValue } from './injectionKeys'

export type FormFieldValue = string | number | null | undefined

const props = defineProps<{
  name: string
}>()

const form = inject(FORM_CONTEXT_KEY, null)

const name = computed(() => props.name)
const rawValue = computed(() => form?.getFieldValue(props.name))
const value = computed<FormFieldValue>(() => {
  const current = rawValue.value
  if (
    typeof current === 'string' ||
    typeof current === 'number' ||
    current === null ||
    current === undefined
  ) {
    return current
  }
  return undefined
})
const errorMessage = computed(() => form?.getFieldError(props.name))
const meta = computed(() => ({
  valid: !errorMessage.value,
  dirty: form?.isFieldDirty(props.name) ?? false,
  touched: form?.isFieldTouched(props.name) ?? false,
}))

function extractEventValue(raw: FormValue): FormValue {
  if (typeof Event !== 'undefined' && raw instanceof Event) {
    const target = raw.target as HTMLInputElement | null
    if (!target) return raw
    return target.type === 'checkbox' ? target.checked : target.value
  }
  return raw
}

function handleChange(raw: FormValue, shouldValidate?: boolean): void {
  form?.setFieldValue(props.name, extractEventValue(raw), shouldValidate)
}

function handleBlur(): void {
  form?.touchField(props.name)
}

function setValue(next: FormValue): void {
  form?.setFieldValue(props.name, next)
}

const componentField = computed(() => ({
  name: props.name,
  modelValue: value.value ?? undefined,
  'onUpdate:modelValue': (next: FormValue) => handleChange(next),
  onBlur: handleBlur,
}))

provide(FORM_FIELD_CONTEXT_KEY, {
  name,
  errorMessage,
  meta,
})
</script>

<template>
  <slot
    :value="value"
    :raw-value="rawValue"
    :error-message="errorMessage"
    :meta="meta"
    :handle-change="handleChange"
    :handle-blur="handleBlur"
    :set-value="setValue"
    :component-field="componentField"
  />
</template>
