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
import { Spinner } from '@mts241alikhlash/ui/spinner'
import type { ImportPreview } from '@/features/exam-bank/types'
import ImportPreviewPanel from './ImportPreviewPanel.vue'

defineProps<{
  open: boolean
  preview: ImportPreview | null
  confirmDuplicates: boolean
  importing: boolean
  canSubmit: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:confirmDuplicates': [value: boolean]
  submit: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    :busy="importing"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Pratinjau impor</DialogTitle>
        <DialogDescription class="sr-only">
          Pratinjau soal yang dibaca dari berkas, sebelum disimpan.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <ImportPreviewPanel
          v-if="preview"
          :confirm-duplicates="confirmDuplicates"
          :preview="preview"
          @update:confirm-duplicates="emit('update:confirmDuplicates', $event)"
        />
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="importing"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="importing || !canSubmit"
          @click="emit('submit')"
        >
          <Spinner v-if="importing" />
          {{ importing ? 'Mengimpor…' : 'Impor' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
