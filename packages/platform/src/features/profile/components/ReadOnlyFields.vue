<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

defineProps<{
  fields: { label: string; value?: string | null; wide?: boolean }[]
}>()

const fieldId = useId()
</script>

<template>
  <div class="grid gap-4 py-4 md:grid-cols-2">
    <FloatingLabelField
      v-for="(field, index) in fields"
      :key="field.label"
      :label="field.label"
      :for="`${fieldId}-${index}`"
      :class="{ 'md:col-span-2': field.wide }"
      floating
    >
      <Input
        :id="`${fieldId}-${index}`"
        :model-value="field.value ?? ''"
        disabled
        class="disabled:opacity-100 disabled:bg-muted/20 disabled:cursor-default disabled:text-foreground disabled:border-border/80"
      />
    </FloatingLabelField>
  </div>
</template>
