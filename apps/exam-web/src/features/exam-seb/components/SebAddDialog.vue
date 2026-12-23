<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import * as z from 'zod'
import { FileDropzone } from '@mts241alikhlash/ui'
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
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { examSebApi, type SebConfig } from '../api/examSebApi'

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [config: SebConfig] }>()

const serverError = ref<string | null>(null)

const { handleSubmit, resetForm, setFieldValue, errors, values, isSubmitting } =
  useForm({
    validationSchema: toTypedSchema(
      z.object({
        name: z
          .string()
          .trim()
          .min(1, 'Nama konfigurasi wajib diisi.')
          .max(100, 'Nama konfigurasi maksimal 100 karakter.'),
        configKey: z.string().trim().min(1, 'Kunci konfigurasi wajib diisi.'),
        file: z.instanceof(File, { error: 'Pilih berkas .seb.' }),
      }),
    ),
    initialValues: { name: '', configKey: '' },
  })

watch(open, (isOpen) => {
  if (!isOpen) return
  resetForm()
  serverError.value = null
})

function onFileChange(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0]
  if (file) setFieldValue('file', file)
}

const submit = handleSubmit(async (form) => {
  serverError.value = null
  try {
    const created = await examSebApi.create(form)
    emit('saved', created)
    open.value = false
    toast.success(`Konfigurasi ${created.name} disimpan.`)
  } catch (err: unknown) {
    serverError.value = readServiceError(err, 'Konfigurasi gagal disimpan.')
  }
})
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tambah konfigurasi</DialogTitle>
        <DialogDescription>
          Kunci konfigurasi ada di SEB Config Tool pada bagian Config Key.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          class="space-y-4"
          @submit.prevent="submit"
        >
          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama konfigurasi"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                data-test="seb-name"
                maxlength="100"
              />
            </FormControl>
          </FloatingField>
          <FloatingField
            v-slot="{ componentField }"
            name="configKey"
            label="Kunci konfigurasi (Config Key)"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                data-test="seb-key"
                autocomplete="off"
              />
            </FormControl>
          </FloatingField>
          <div class="space-y-1">
            <FileDropzone
              accept=".seb"
              aria-label="Berkas .seb"
              placeholder="Klik atau tarik berkas .seb ke sini"
              :file-name="values.file?.name ?? null"
              :invalid="Boolean(errors.file)"
              data-test="seb-file"
              @change="onFileChange"
            />
            <p
              v-if="errors.file"
              class="text-xs text-destructive"
            >
              {{ errors.file }}
            </p>
          </div>
          <p
            v-if="serverError !== null"
            role="alert"
            class="text-sm text-destructive"
          >
            {{ serverError }}
          </p>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          variant="outline"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          :disabled="isSubmitting"
          data-test="seb-submit"
          @click="submit"
        >
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
