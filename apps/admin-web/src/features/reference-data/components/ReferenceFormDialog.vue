<script setup lang="ts">
import { ref, watch } from 'vue'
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
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { createReferenceSchema } from '../schemas/referenceSchema'
import type { ReferenceFormPayload, ReferenceRecord } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editing: ReferenceRecord | null
    singularLabel: string
    showCode?: boolean
    codeLabel?: string
    codePlaceholder?: string
    nameLabel?: string
    namePlaceholder?: string
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  {
    showCode: false,
    codeLabel: 'Kode',
    codePlaceholder: '',
    nameLabel: 'Nama',
    namePlaceholder: '',
    submitting: false,
    errorMessage: null,
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: ReferenceFormPayload]
}>()

const isActive = ref(true)

const { handleSubmit, resetForm } = useForm({
  validationSchema: createReferenceSchema(props.showCode),
  initialValues: { code: '', name: '' },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    isActive.value = editing?.isActive ?? true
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
  const payload: ReferenceFormPayload = {
    name: values.name.trim(),
    isActive: isActive.value,
  }
  if (props.showCode) {
    payload.code = (values.code ?? '').trim()
  }
  emit('submit', payload)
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
          {{ editing ? `Ubah ${singularLabel}` : `Tambah ${singularLabel}` }}
        </DialogTitle>
        <DialogDescription>
          Lengkapi informasi {{ singularLabel.toLowerCase() }} di bawah ini.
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
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <FloatingField
            v-if="showCode"
            v-slot="{ componentField }"
            name="code"
            :label="codeLabel"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :placeholder="codePlaceholder"
                :disabled="Boolean(editing) || submitting"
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
                :placeholder="namePlaceholder"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <div
            class="flex items-center justify-between rounded-md border px-3 py-2"
          >
            <Label for="reference-active-switch">Status Aktif</Label>
            <Switch
              id="reference-active-switch"
              :model-value="isActive"
              :disabled="submitting"
              @update:model-value="(val: boolean) => (isActive = val)"
            />
          </div>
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
