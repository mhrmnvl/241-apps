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
  subtitle?: string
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
      <CardHeader
        standard
        class="print:hidden"
      >
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="backLabel"
            :label="backLabel"
            @click="emit('back')"
          />
          <div class="min-w-0">
            <div class="flex min-w-0 items-center gap-2">
              <CardTitle size="lg">{{ title }}</CardTitle>
              <slot name="badge" />
            </div>
            <p
              v-if="subtitle"
              class="truncate text-xs text-muted-foreground"
            >
              {{ subtitle }}
            </p>
          </div>
        </div>
        <slot name="actions" />
      </CardHeader>

      <CardContent
        variant="standard"
        class="min-h-0 flex-1 space-y-4 overflow-auto"
      >
        <slot />
      </CardContent>

      <CardFooter
        v-if="$slots.footer"
        class="print:hidden"
      >
        <slot name="footer" />
      </CardFooter>
      <CardFooter
        v-else
        plain
        class="print:hidden"
      />
    </Card>

    <slot name="dialogs" />
  </div>
</template>
