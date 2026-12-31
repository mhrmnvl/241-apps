<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { PublishingFormCard } from '@/features/publishing'
import EmployeeField from '../components/EmployeeField.vue'
import { useEmployeeMessageForm } from '../composables/useEmployeeMessageForm'

const { state } = useEmployeeMessageForm()
const { isEdit } = state
</script>

<template>
  <PublishingFormCard :state="state">
    <EmployeeField :is-fixed="isEdit" />
    <FloatingField
      v-slot="{ componentField }"
      name="message"
      label="Pesan untuk Siswa"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          maxlength="200"
          placeholder="mis. Bertanya itu tanda kamu sedang belajar."
        />
      </FormControl>
    </FloatingField>
  </PublishingFormCard>
</template>
