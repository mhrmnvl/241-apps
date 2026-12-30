<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useId } from 'vue'

defineProps<{ title: string }>()

const titleId = useId()
</script>

<template>
  <Card
    role="group"
    :aria-labelledby="titleId"
  >
    <CardHeader>
      <CardTitle :id="titleId">{{ title }}</CardTitle>
    </CardHeader>
    <CardContent class="flex flex-col items-start gap-4">
      <slot />
    </CardContent>
  </Card>
</template>
