<script setup lang="ts">
import { watch } from 'vue'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { sequenceOffsetSchema } from '../schemas/templatesSchemas'
import type { LetterCategoryWithSequence } from '../types'

const props = defineProps<{
  open: boolean
  category: LetterCategoryWithSequence | null
  initialYear: number
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { categoryId: string; year: number; lastNumber: number }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: sequenceOffsetSchema,
  initialValues: {
    year: props.initialYear,
    lastNumber: 0,
  },
})

watch(
  () => [props.open, props.category, props.initialYear] as const,
  ([isOpen, category, initialYear]) => {
    if (!isOpen || !category) return
    resetForm({
      values: {
        year: category.sequenceYear || initialYear,
        lastNumber: category.lastNumber,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.category) return
  emit('submit', {
    categoryId: props.category.id,
    year: form.year,
    lastNumber: form.lastNumber,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="sequence-offset-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Atur Nomor Urut Kategori</DialogTitle>
        <DialogDescription>
          Sesuaikan nomor urut terakhir untuk kategori surat pada tahun
          berjalan.
        </DialogDescription>
      </DialogHeader>

      <form
        data-testid="sequence-offset-form"
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
            data-testid="sequence-offset-error"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <dl
            v-if="category"
            class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
          >
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Kategori</dt>
              <dd class="text-control font-medium text-foreground">
                {{ category.code }} — {{ category.name }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Urutan Saat Ini
              </dt>
              <dd class="text-control font-medium text-foreground tabular-nums">
                {{ category.lastNumber }}
              </dd>
            </div>
          </dl>

          <FloatingField
            v-slot="{ componentField }"
            name="year"
            label="Tahun"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                type="number"
                min="2000"
                max="2100"
                class="tabular-nums"
                data-testid="sequence-year-input"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="lastNumber"
            label="Nomor Urut Terakhir"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                type="number"
                min="0"
                max="999999"
                class="tabular-nums"
                data-testid="sequence-last-number-input"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
