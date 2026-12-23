<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import * as z from 'zod'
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

const { handleSubmit, resetForm, isSubmitting } = useForm({
  validationSchema: toTypedSchema(
    z.object({
      name: z
        .string()
        .trim()
        .min(1, 'Nama konfigurasi wajib diisi.')
        .max(100, 'Nama konfigurasi maksimal 100 karakter.'),
      quitPassword: z
        .string()
        .refine(
          (value) => value === '' || (value.length >= 6 && value.length <= 100),
          'Sandi keluar 6–100 karakter, atau kosongkan.',
        ),
    }),
  ),
  initialValues: { name: '', quitPassword: '' },
})

watch(open, (isOpen) => {
  if (!isOpen) return
  resetForm()
  serverError.value = null
})

const submit = handleSubmit(async ({ name, quitPassword }) => {
  serverError.value = null
  try {
    const created = await examSebApi.generate(
      quitPassword ? { name, quitPassword } : { name },
    )
    emit('saved', created)
    open.value = false
    toast.success(`Konfigurasi ${created.name} dibuat.`)
  } catch (err: unknown) {
    serverError.value = readServiceError(err, 'Konfigurasi gagal dibuat.')
  }
})
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Buat konfigurasi</DialogTitle>
        <DialogDescription>
          Server membuat berkas .seb yang membuka daftar ujian siswa dan
          mencatat kuncinya. Tidak perlu SEB Config Tool.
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
                data-test="seb-generate-name"
                maxlength="100"
              />
            </FormControl>
          </FloatingField>
          <div class="space-y-1">
            <FloatingField
              v-slot="{ componentField }"
              name="quitPassword"
              label="Sandi keluar (opsional)"
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  data-test="seb-generate-password"
                  type="password"
                  autocomplete="new-password"
                  maxlength="100"
                />
              </FormControl>
            </FloatingField>
            <p class="text-xs text-muted-foreground">
              Kosongkan agar siswa bisa keluar dari SEB setelah selesai.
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
          data-test="seb-generate-submit"
          @click="submit"
        >
          Buat
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
