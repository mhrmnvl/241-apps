<script setup lang="ts">
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import AdmissionField from '../../shared/components/AdmissionField.vue'

defineProps<{ disabled?: boolean; emailError?: string | null }>()
defineEmits<{ 'clear-email-error': [] }>()
</script>

<template>
  <AdmissionField
    v-slot="{ componentField, errorMessage }"
    name="fullName"
    label="Nama Lengkap Calon Santri"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="fullName"
        autocomplete="name"
        :disabled="disabled"
        :aria-invalid="Boolean(errorMessage) || undefined"
      />
    </FormControl>
  </AdmissionField>

  <div class="space-y-1">
    <AdmissionField
      v-slot="{ componentField, errorMessage }"
      name="email"
      label="Email"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          name="email"
          type="email"
          autocomplete="email"
          :disabled="disabled"
          :aria-invalid="Boolean(errorMessage || emailError) || undefined"
          @input="$emit('clear-email-error')"
        />
      </FormControl>
    </AdmissionField>
    <p
      v-if="emailError"
      role="alert"
      class="text-xs text-destructive"
    >
      {{ emailError }}
    </p>
  </div>

  <AdmissionField
    v-slot="{ componentField, errorMessage }"
    name="password"
    label="Kata Sandi"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="password"
        type="password"
        autocomplete="new-password"
        :disabled="disabled"
        :aria-invalid="Boolean(errorMessage) || undefined"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField, errorMessage }"
    name="passwordConfirm"
    label="Konfirmasi Kata Sandi"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="passwordConfirm"
        type="password"
        autocomplete="new-password"
        :disabled="disabled"
        :aria-invalid="Boolean(errorMessage) || undefined"
      />
    </FormControl>
  </AdmissionField>
</template>
