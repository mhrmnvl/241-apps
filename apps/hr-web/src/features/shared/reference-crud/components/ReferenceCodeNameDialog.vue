<script setup lang="ts">
import { computed, watch } from 'vue'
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
import { createReferenceTypedSchema } from '../schemas/referenceSchema'
import type { ReferenceCreatePayload, ReferenceRecord } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editing: ReferenceRecord | null
    singularLabel: string
    codeLabel: string
    codePlaceholder?: string
    codeMaxLength?: number
    nameLabel: string
    namePlaceholder?: string
    submitting: boolean
    errorMessage: string | null
  }>(),
  {
    codePlaceholder: '',
    codeMaxLength: 30,
    namePlaceholder: '',
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: ReferenceCreatePayload]
}>()

const isEdit = computed(() => props.editing !== null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: createReferenceTypedSchema(props.codeMaxLength),
  initialValues: {
    code: '',
    name: '',
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', { code: values.code.trim(), name: values.name.trim() })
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
          {{ isEdit ? `Ubah ${singularLabel}` : `Tambah ${singularLabel}` }}
        </DialogTitle>
        <DialogDescription>
          Isi data {{ singularLabel.toLowerCase() }}.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <FloatingField
            v-slot="{ componentField }"
            name="code"
            :label="codeLabel"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :maxlength="codeMaxLength"
                :placeholder="codePlaceholder"
                :disabled="submitting || isEdit"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="name"
            :label="nameLabel"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="100"
                :placeholder="namePlaceholder"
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
