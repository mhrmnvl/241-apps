<script setup lang="ts">
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { computed, ref, watch } from 'vue'
import { pdfFileError } from '@/shared/format'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { downloadSchema } from '../schemas/downloadSchema'
import type { DownloadAdminDto, DownloadSavePayload } from '../types'

const props = defineProps<{
  open: boolean
  item: DownloadAdminDto | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: DownloadSavePayload]
}>()

const isEdit = computed(() => Boolean(props.item))
const pickedFile = ref<File | null>(null)
const fileError = ref<string | null>(null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(downloadSchema),
  initialValues: { title: '', description: '', isActive: true },
})

watch(
  () => [props.open, props.item] as const,
  ([isOpen, current]) => {
    if (!isOpen) return
    pickedFile.value = null
    fileError.value = null
    resetForm({
      values: {
        title: current?.title ?? '',
        description: current?.description ?? '',
        isActive: current?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

function pickFile(event: Event): void {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0] ?? null
  if (!file) {
    pickedFile.value = null
    return
  }
  const err = pdfFileError(file)
  if (err) {
    fileError.value = err
    pickedFile.value = null
    input.value = ''
    return
  }
  fileError.value = null
  pickedFile.value = file
}

const onSubmit = handleSubmit((parsed) => {
  if (!isEdit.value && !pickedFile.value) {
    fileError.value = 'Berkas PDF wajib diunggah.'
    return
  }
  emit('save', {
    title: parsed.title.trim(),
    description: parsed.description.trim(),
    isActive: parsed.isActive,
    file: pickedFile.value,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEdit ? 'Ubah Berkas Unduhan' : 'Tambah Berkas Unduhan' }}
        </DialogTitle>
        <DialogDescription>
          Berkas PDF yang ditampilkan di halaman depan PPDB.
        </DialogDescription>
      </DialogHeader>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <form
          id="download-form"
          class="dialog-body space-y-2"
          @submit.prevent="onSubmit"
        >
          <AdmissionField
            v-slot="{ componentField }"
            name="title"
            label="Judul"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="100"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            name="description"
            label="Keterangan"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="255"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ rawValue, handleChange }"
            name="isActive"
            label="Status"
            required
          >
            <Select
              :model-value="String(rawValue === true)"
              :disabled="isSaving"
              @update:model-value="handleChange($event === 'true')"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="true">Aktif</SelectItem>
                <SelectItem value="false">Nonaktif</SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>

          <div class="space-y-1.5 pt-2">
            <p class="text-control font-medium">
              Berkas PDF
              <span
                v-if="!isEdit"
                class="text-destructive"
              >
                *
              </span>
            </p>
            <FileDropzone
              :file-name="pickedFile?.name ?? item?.fileName"
              clearable
              :disabled="isSaving"
              :invalid="!!fileError"
              aria-label="Pilih berkas PDF"
              hint="Format PDF, maks. 5 MB"
              @change="pickFile"
              @clear="pickedFile = null"
            />
            <p
              v-if="fileError"
              class="text-control text-destructive"
            >
              {{ fileError }}
            </p>
          </div>
        </form>
      </div>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="download-form"
          :disabled="isSaving"
        >
          {{ isSaving ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
