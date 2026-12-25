<script setup lang="ts">
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import type { NisPreviewDto } from '../types'

defineProps<{
  open: boolean
  loading: boolean
  error: string
  preview: NisPreviewDto | null
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    :busy="acting"
    @update:open="(next) => !next && emit('close')"
  >
    <DialogContent
      data-test="nis-dialog"
      size="md"
    >
      <DialogHeader standard>
        <DialogTitle>Susun NIS</DialogTitle>
        <DialogDescription>
          Urutan abjad menurut nama, satu urutan untuk seluruh tingkat kelas di
          tahun ajaran ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <p
          v-if="loading"
          class="text-control text-muted-foreground"
        >
          Memuat pratinjau…
        </p>
        <Alert
          v-else-if="error"
          variant="destructive"
        >
          <AlertDescription>{{ error }}</AlertDescription>
        </Alert>
        <div
          v-else-if="preview"
          class="space-y-3 text-control"
        >
          <p>
            <strong>{{ preview.changes }} NIS berubah</strong>,
            {{ preview.created }} NIS baru.
          </p>
          <ul
            v-if="preview.rows.length"
            class="max-h-48 list-disc space-y-1 overflow-y-auto pl-5"
          >
            <li
              v-for="item in preview.rows"
              :key="item.applicationId"
            >
              {{ item.applicantName }}:
              <template v-if="item.previous">
                {{ item.previous }} → {{ item.nis }}
              </template>
              <template v-else>{{ item.nis }} (baru)</template>
            </li>
          </ul>
          <div v-if="preview.skipped.length">
            <p class="font-medium">Dilewati</p>
            <ul class="list-disc pl-5">
              <li
                v-for="item in preview.skipped"
                :key="item.applicationId"
              >
                {{ item.applicantName }}: {{ refusalSentence(item.refusal) }}
              </li>
            </ul>
          </div>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="acting"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          type="button"
          data-test="confirm-nis-compose"
          :disabled="acting || loading || !preview"
          @click="emit('confirm')"
        >
          {{ acting ? 'Menyusun…' : 'Susun' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
