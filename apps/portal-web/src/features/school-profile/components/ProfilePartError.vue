<script setup lang="ts">
import { FormField } from '@mts241alikhlash/ui/form'

defineProps<{ name: string }>()
</script>

<template>
  <FormField
    v-slot="{ errorMessage }"
    :name="name"
  >
    <p
      v-if="errorMessage"
      role="alert"
      class="text-xs text-destructive"
    >
      {{ errorMessage }}
    </p>
  </FormField>
</template>
