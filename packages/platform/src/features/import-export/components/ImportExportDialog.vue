<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Download, FileSpreadsheet, Inbox, Info, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import type { ImportExportLabels } from '../types'
import ImportDropzone from './ImportDropzone.vue'

const props = defineProps<{
  open: boolean
  isProcessing: boolean
  hideExport?: boolean
  labels: ImportExportLabels
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  downloadTemplate: []
  exportData: []
  importData: [file: File]
}>()

const open = computed({
  get: () => props.open,
  set: (val: boolean) => {
    if (!props.isProcessing) emit('update:open', val)
  },
})

const activeTab = ref('import')
const selectedFile = ref<File | null>(null)

function handleImport() {
  if (selectedFile.value) emit('importData', selectedFile.value)
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen || !props.isProcessing) {
      selectedFile.value = null
    }
  },
)
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle class="flex items-center gap-2">
          <FileSpreadsheet class="size-5 text-success" />
          Manajemen Data Excel
        </DialogTitle>
        <DialogDescription>{{ labels.dialogDescription }}</DialogDescription>
      </DialogHeader>

      <DialogBody>
        <Tabs
          v-model="activeTab"
          class="w-full space-y-4"
        >
          <TabsList
            v-if="!hideExport"
            class="grid w-full grid-cols-2"
          >
            <TabsTrigger value="import">
              {{ labels.importTabLabel }}
            </TabsTrigger>
            <TabsTrigger value="export">Ekspor Data</TabsTrigger>
          </TabsList>

          <TabsContent
            value="import"
            class="space-y-4"
          >
            <ImportDropzone
              v-model:selected-file="selectedFile"
              :is-processing="isProcessing"
            />

            <Alert>
              <Info class="size-4" />
              <AlertTitle>Penting</AlertTitle>
              <AlertDescription>
                Pastikan kolom sesuai format sistem. Unduh template jika belum
                memilikinya.
              </AlertDescription>
            </Alert>

            <div class="flex items-center justify-between pt-1">
              <Button
                variant="outline"
                :disabled="isProcessing"
                @click="emit('downloadTemplate')"
              >
                <Download class="size-3.5" />
                Unduh Template
              </Button>
              <Button
                :disabled="!selectedFile || isProcessing"
                @click="handleImport"
              >
                <Loader2
                  v-if="isProcessing"
                  class="size-4 animate-spin"
                />
                {{ isProcessing ? 'Memproses...' : 'Mulai Impor' }}
              </Button>
            </div>
          </TabsContent>

          <TabsContent
            v-if="!hideExport"
            value="export"
            class="space-y-4"
          >
            <div
              class="space-y-3 rounded-xl border bg-muted/30 p-6 text-center"
            >
              <div
                class="mx-auto flex size-12 items-center justify-center rounded-full bg-success-soft text-success"
              >
                <Inbox class="size-6" />
              </div>
              <h3 class="font-medium">{{ labels.exportHeading }}</h3>
              <p class="mx-auto max-w-[300px] text-xs text-muted-foreground">
                {{ labels.exportDescription }}
              </p>
            </div>
            <Button
              class="w-full"
              @click="emit('exportData')"
            >
              <Download class="size-4" />
              Ekspor Semua Data ke .xlsx
            </Button>
          </TabsContent>
        </Tabs>
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
