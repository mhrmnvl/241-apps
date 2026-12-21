<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'

defineProps<{
  open: boolean
  title: string
  description: string
  activeCount: number
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  reset: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>{{ title }}</DialogTitle>
        <DialogDescription>{{ description }}</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <slot />
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="activeCount === 0"
          @click="emit('reset')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
