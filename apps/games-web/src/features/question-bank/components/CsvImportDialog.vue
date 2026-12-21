<script setup lang="ts">
import { ref, watch } from 'vue'
import { Download, FileSpreadsheet } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { triggerTextDownload } from '../composables/useQuestionBank'
import { buildCsvTemplate, parseQuestionsCsv } from '../domain/csv-parser'
import type { CsvParseResult, QuestionItem } from '../domain/types'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  import: [
    payload: { title: string; subject: string; questions: QuestionItem[] },
  ]
}>()

const title = ref('')
const subject = ref('')
const filename = ref('')
const parseResult = ref<CsvParseResult | null>(null)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    title.value = ''
    subject.value = ''
    filename.value = ''
    parseResult.value = null
  },
)

function downloadTemplate(): void {
  triggerTextDownload(
    'template-soal-241games.csv',
    buildCsvTemplate(),
    'text/csv;charset=utf-8',
  )
}

async function onFileSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement | null
  const file = input?.files?.[0]
  if (!file) return
  filename.value = file.name
  if (!title.value.trim()) {
    title.value = file.name.replace(/\.csv$/i, '')
  }
  try {
    const text = await file.text()
    parseResult.value = parseQuestionsCsv(text)
  } catch {
    parseResult.value = {
      questions: [],
      errors: [
        { rowNumber: 1, message: 'File CSV gagal dibaca. Coba pilih ulang.' },
      ],
    }
  } finally {
    if (input) input.value = ''
  }
}

function confirmImport(): void {
  if (!parseResult.value || parseResult.value.questions.length === 0) return
  emit('import', {
    title: title.value.trim() || 'Paket Impor CSV',
    subject: subject.value.trim(),
    questions: parseResult.value.questions,
  })
  emit('update:open', false)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Impor Soal dari CSV (Excel / Sheets)</DialogTitle>
        <DialogDescription>
          Mendukung pemisah koma (,) maupun titik koma (;) dari Excel. Gambar
          dapat ditambahkan lewat editor setelah impor.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-muted/40 p-3"
        >
          <span class="text-sm text-muted-foreground">
            Belum punya format tabelnya? Unduh contoh template CSV dulu.
          </span>
          <Button
            type="button"
            variant="outline"
            size="sm"
            @click="downloadTemplate"
          >
            <Download class="size-4" />
            Unduh Template CSV
          </Button>
        </div>

        <div class="grid gap-4 sm:grid-cols-2">
          <div class="space-y-1.5">
            <Label for="csv-pack-title">Judul Paket</Label>
            <Input
              id="csv-pack-title"
              v-model="title"
              placeholder="Contoh: IPA Kelas 7 Bab 1"
            />
          </div>
          <div class="space-y-1.5">
            <Label for="csv-pack-subject">Mata Pelajaran (opsional)</Label>
            <Input
              id="csv-pack-subject"
              v-model="subject"
              placeholder="Contoh: IPA"
            />
          </div>
        </div>

        <div class="space-y-1.5">
          <Label for="csv-file-input">Pilih File CSV</Label>
          <input
            id="csv-file-input"
            data-testid="csv-file-input"
            type="file"
            accept=".csv,text/csv"
            class="block w-full cursor-pointer rounded-md border border-input bg-background px-3 py-2 text-sm"
            @change="onFileSelected"
          />
          <p
            v-if="filename"
            class="flex items-center gap-1.5 text-xs text-muted-foreground"
          >
            <FileSpreadsheet class="size-3.5" />
            {{ filename }}
          </p>
        </div>

        <div
          v-if="parseResult"
          class="space-y-3"
        >
          <div class="flex flex-wrap items-center gap-2">
            <Badge variant="default">
              {{ parseResult.questions.length }} soal valid
            </Badge>
            <Badge
              v-if="parseResult.errors.length > 0"
              variant="destructive"
            >
              {{ parseResult.errors.length }} baris bermasalah
            </Badge>
          </div>

          <Alert
            v-if="parseResult.errors.length > 0"
            variant="destructive"
          >
            <AlertDescription>
              <ul class="max-h-36 space-y-1 overflow-y-auto text-xs">
                <li
                  v-for="err in parseResult.errors"
                  :key="`${err.rowNumber}-${err.message}`"
                >
                  Baris {{ err.rowNumber }}: {{ err.message }}
                </li>
              </ul>
            </AlertDescription>
          </Alert>
        </div>
      </DialogBody>

      <DialogFooter>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!parseResult || parseResult.questions.length === 0"
          @click="confirmImport"
        >
          Impor {{ parseResult?.questions.length ?? 0 }} Soal Valid
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
