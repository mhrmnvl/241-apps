<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

const resource = defineModel<string>('resource', { required: true })
const action = defineModel<string>('action', { required: true })
const id = useId()
</script>

<template>
  <FloatingLabelField
    label="Filter Modul"
    :for="`${id}-resource`"
    :floating="resource.length > 0"
  >
    <Input
      :id="`${id}-resource`"
      v-model="resource"
      data-testid="audit-filter-resource"
      placeholder="Contoh: students, roles"
    />
  </FloatingLabelField>

  <FloatingLabelField
    label="Filter Aksi"
    :for="`${id}-action`"
    :floating="action.length > 0"
  >
    <Input
      :id="`${id}-action`"
      v-model="action"
      data-testid="audit-filter-action"
      placeholder="Contoh: create, update"
    />
  </FloatingLabelField>
</template>
