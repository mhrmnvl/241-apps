<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  disabled?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="attendeesSummary"
    label="Peserta Sesi"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        placeholder="Contoh: Santri &amp; Guru BK"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="confidentialNotes"
    label="Catatan Konseling Rahasia"
    required
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="4"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="assessment"
    label="Asesmen / Analisis"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="actionPlan"
    label="Rencana Tindak Lanjut"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
