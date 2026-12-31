<script setup lang="ts">
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'

defineProps<{ id: string; label: string; hint: string; disabled?: boolean }>()
const isPublic = defineModel<boolean>({ required: true })
</script>

<template>
  <div class="flex items-start gap-3 rounded-md border p-3">
    <Switch
      :id="id"
      v-model="isPublic"
      :disabled="disabled"
      :aria-describedby="`${id}-hint`"
    />
    <div class="space-y-0.5">
      <Label :for="id">{{ label }}</Label>
      <p
        :id="`${id}-hint`"
        class="text-xs text-muted-foreground"
      >
        {{ hint }}
      </p>
    </div>
  </div>
</template>
