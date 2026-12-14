<script setup lang="ts">
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'

const selectedDate = defineModel<string>({ required: true })
const emit = defineEmits<{ shift: [days: number] }>()
</script>

<template>
  <div class="flex items-end gap-2">
    <FloatingLabelField
      label="Tanggal"
      floating
      class="w-40"
    >
      <DatePicker v-model="selectedDate" />
    </FloatingLabelField>
    <Button
      variant="outline"
      size="icon"
      aria-label="Hari sebelumnya"
      @click="emit('shift', -1)"
    >
      <ChevronLeft class="size-4" />
    </Button>
    <Button
      variant="outline"
      size="icon"
      aria-label="Hari berikutnya"
      @click="emit('shift', 1)"
    >
      <ChevronRight class="size-4" />
    </Button>
  </div>
</template>
