<script setup lang="ts">
import { FileDropzone } from '@mts241alikhlash/ui'
import { Label } from '@mts241alikhlash/ui/label'

defineProps<{
  fileName: string | null
  clearable: boolean
  errorMessage: string | null
  disabled?: boolean
}>()

const emit = defineEmits<{
  change: [event: Event]
  clear: []
}>()
</script>

<template>
  <div class="space-y-2 sm:col-span-2">
    <Label>Bukti Transaksi (Opsional)</Label>
    <FileDropzone
      accept=".pdf,.jpg,.jpeg,.png"
      hint="Format PDF, JPG, atau PNG (maks. 5 MB)"
      :file-name="fileName"
      :clearable="clearable"
      :invalid="Boolean(errorMessage)"
      :disabled="disabled"
      aria-label="Unggah bukti transaksi"
      @change="emit('change', $event)"
      @clear="emit('clear')"
    />
    <p
      v-if="errorMessage"
      role="alert"
      class="text-control text-destructive"
    >
      {{ errorMessage }}
    </p>
  </div>
</template>
