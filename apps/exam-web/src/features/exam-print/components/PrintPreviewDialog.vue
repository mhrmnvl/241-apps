<script setup lang="ts">
import { Printer } from '@lucide/vue'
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
  printDisabled?: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  print: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      class="sm:max-w-[min(calc(100%-2rem),210mm)]"
    >
      <DialogHeader standard>
        <DialogTitle>{{ title }}</DialogTitle>
        <DialogDescription>{{ description }}</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4 overflow-x-hidden">
        <div
          class="mx-auto w-full max-w-[190mm] rounded-md border p-2 print:hidden"
        >
          <slot />
        </div>
      </DialogBody>
      <DialogFooter standard>
        <Button
          :disabled="printDisabled"
          @click="emit('print')"
        >
          <Printer class="size-4" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
