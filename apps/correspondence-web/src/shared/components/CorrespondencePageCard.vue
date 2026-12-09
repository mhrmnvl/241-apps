<script setup lang="ts">
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  title?: string
}>()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <slot name="header">
          <CardTitle size="lg">{{ title }}</CardTitle>
          <slot name="actions" />
        </slot>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <slot />
      </CardContent>
      <CardFooter plain />
    </Card>

    <slot name="dialogs" />
  </div>
</template>
