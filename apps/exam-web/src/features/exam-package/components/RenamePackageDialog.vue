<script setup lang="ts">
import { ref, useId, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import * as z from 'zod'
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
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { examPackageService } from '../services/examPackageService'

const props = defineProps<{
  open: boolean
  packageId: string
  title: string
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; renamed: [] }>()

const formId = useId()
const saving = ref(false)
const error = ref<string | null>(null)

const schema = toTypedSchema(
  z.object({
    title: z
      .string()
      .trim()
      .min(1, 'Judul wajib diisi')
      .max(200, 'Judul maksimal 200 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { title: props.title },
})

watch(
  () => [props.open, props.title] as const,
  ([open, title]) => {
    if (!open) return
    resetForm({ values: { title } })
    error.value = null
  },
)

const save = handleSubmit(async (values) => {
  if (saving.value) return
  saving.value = true
  error.value = null
  const result = await examPackageService.rename(props.packageId, values.title)
  saving.value = false
  if (!result.success) {
    error.value = result.error
    return
  }
  emit('renamed')
  emit('update:open', false)
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Ganti Judul</DialogTitle>
        <DialogDescription>Ganti judul paket soal.</DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          :id="formId"
          class="space-y-4"
          @submit.prevent="save"
        >
          <Alert
            v-if="error"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ error }}</AlertDescription>
          </Alert>
          <FloatingField
            v-slot="{ componentField }"
            name="title"
            label="Judul"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="200"
              />
            </FormControl>
          </FloatingField>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
          :disabled="saving"
        >
          {{ saving ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
