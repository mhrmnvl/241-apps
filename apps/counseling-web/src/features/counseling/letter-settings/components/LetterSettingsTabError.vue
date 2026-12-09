<script setup lang="ts">
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  title: string
  description: string
}>()

const emit = defineEmits<{
  retry: []
}>()
</script>

<template>
  <Alert
    variant="destructive"
    role="alert"
  >
    <AlertTitle>{{ title }}</AlertTitle>
    <AlertDescription class="flex items-center justify-between gap-2">
      <span>{{ description }}</span>
      <Button
        type="button"
        variant="outline"
        @click="emit('retry')"
      >
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>
</template>
