<script setup lang="ts">
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import BackButton from './BackButton.vue'

defineProps<{
  title: string
  backLabel?: string
}>()

const emit = defineEmits<{ back: [] }>()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="backLabel"
            :label="backLabel"
            @click="emit('back')"
          />
          <CardTitle size="lg">{{ title }}</CardTitle>
        </div>
        <slot name="actions" />
      </CardHeader>

      <CardContent
        variant="standard"
        class="min-h-0 flex-1 space-y-4 overflow-auto"
      >
        <slot />
      </CardContent>

      <CardFooter v-if="$slots.footer">
        <slot name="footer" />
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>

    <slot name="dialogs" />
  </div>
</template>
