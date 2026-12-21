<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'

withDefaults(
  defineProps<{
    message: string
    actionLabel?: string
  }>(),
  { actionLabel: 'Coba lagi' },
)

const emit = defineEmits<{ retry: [] }>()
</script>

<template>
  <Alert
    variant="destructive"
    class="shrink-0"
  >
    <AlertCircle class="size-4" />
    <AlertDescription class="flex items-center justify-between gap-3">
      <span>{{ message }}</span>
      <Button
        variant="outline"
        size="sm"
        @click="emit('retry')"
      >
        {{ actionLabel }}
      </Button>
    </AlertDescription>
  </Alert>
</template>
