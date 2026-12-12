<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Download, FileSpreadsheet, Inbox, Info, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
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
  labels: ImportExportLabels
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  downloadTemplate: []
  exportData: []
  importData: [file: File]
}>()

const dialogOpen = computed({
  get: () => props.open,
  set: (value: boolean) => {
    if (!props.isProcessing) {
      if (!value) selectedFile.value = null
      emit('update:open', value)
    }
  },
})

const activeTab = ref('import')
const selectedFile = ref<File | null>(null)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) selectedFile.value = null
  },
)

function handleImport() {
  if (selectedFile.value) {
    emit('importData', selectedFile.value)
  }
}
</script>

<template>
  <Dialog v-model:open="dialogOpen">
    <DialogContent class="overflow-hidden p-0 sm:max-w-[450px]">
      <DialogHeader standard>
        <DialogTitle class="flex items-center gap-2">
          <FileSpreadsheet class="size-5 text-success" />
          Manajemen Data Excel
        </DialogTitle>
        <DialogDescription>{{ labels.dialogDescription }}</DialogDescription>
      </DialogHeader>

      <Tabs
        v-model="activeTab"
        class="w-full px-6 pb-4"
      >
        <TabsList class="grid w-full grid-cols-2">
          <TabsTrigger value="import">{{ labels.importTabLabel }}</TabsTrigger>
          <TabsTrigger value="export">Export Data</TabsTrigger>
        </TabsList>

        <div class="py-4">
          <TabsContent
            value="import"
            class="mt-0 space-y-4"
          >
            <ImportDropzone
              v-model:file="selectedFile"
              :is-processing="isProcessing"
            />

            <Alert
              variant="default"
              class="border-info/30 bg-info/10 text-xs text-info"
            >
              <Info class="size-4" />
              <AlertTitle>Penting</AlertTitle>
              <AlertDescription>
                Pastikan kolom sesuai dengan format sistem. Unduh template jika
                belum memilikinya.
              </AlertDescription>
            </Alert>

            <div class="flex items-center justify-between pt-2">
              <Button
                type="button"
                variant="outline"
                :disabled="isProcessing"
                @click="emit('downloadTemplate')"
              >
                <Download class="size-3.5" />
                Unduh Template
              </Button>

              <Button
                type="button"
                :disabled="!selectedFile || isProcessing"
                @click="handleImport"
              >
                <Loader2
                  v-if="isProcessing"
                  class="size-4 animate-spin"
                />
                {{ isProcessing ? 'Memproses...' : 'Mulai Import' }}
              </Button>
            </div>
          </TabsContent>

          <TabsContent
            value="export"
            class="mt-0 space-y-4"
          >
            <div
              class="space-y-3 rounded-xl border bg-muted/30 p-6 text-center"
            >
              <div
                class="mx-auto mb-2 flex h-12 w-12 items-center justify-center rounded-full bg-success/10 text-success ring-4 ring-success/30"
              >
                <Inbox class="size-6" />
              </div>
              <h3 class="font-medium">{{ labels.exportHeading }}</h3>
              <p
                class="mx-auto max-w-[300px] text-xs leading-relaxed text-muted-foreground"
              >
                {{ labels.exportDescription }}
              </p>
            </div>

            <Button
              type="button"
              class="mt-2 w-full"
              @click="emit('exportData')"
            >
              <Download class="size-4" />
              Export Semua Data ke .xlsx
            </Button>
          </TabsContent>
        </div>
      </Tabs>
    </DialogContent>
  </Dialog>
</template>
