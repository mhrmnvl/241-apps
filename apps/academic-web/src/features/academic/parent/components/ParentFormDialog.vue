<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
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
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { ScrollArea } from '@mts241alikhlash/ui/scroll-area'
import type { ReferenceListItem } from '@/features/academic/reference-list'
import { parentFormSchema } from '../schemas/parentSchema'
import type { CreateParentPayload, Parent } from '../types'
import ParentFormFields from './ParentFormFields.vue'

const props = defineProps<{
  open: boolean
  formError: string | null
  isSaving: boolean
  editData?: Parent | null
  occupations: ReferenceListItem[]
  canReadOccupations: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [data: CreateParentPayload]
}>()

const showConfirmAlert = ref(false)
const pendingPayload = ref<CreateParentPayload | null>(null)
const isEditing = computed(() => Boolean(props.editData))

const open = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
})

const occupationOptions = computed<ComboboxOption[]>(() =>
  props.occupations.map((o) => ({ value: o.id, label: o.name })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(parentFormSchema),
  initialValues: {
    name: '',
    nik: '',
    birthPlace: '',
    birthDate: '',
    occupationId: '',
    income: '' as const,
    phone: '',
    email: '',
  },
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    if (data) {
      resetForm({
        values: {
          name: data.name,
          nik: data.nik,
          birthPlace: data.birthPlace,
          birthDate: data.birthDate.slice(0, 10),
          occupationId: data.occupationId,
          income: data.income ?? '',
          phone: data.phone ?? '',
          email: data.email ?? '',
        },
      })
    } else {
      resetForm()
    }
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  const payload: CreateParentPayload = {
    name: values.name,
    nik: values.nik,
    birthPlace: values.birthPlace,
    birthDate: values.birthDate,
    occupationId: values.occupationId,
    income: values.income || null,
    phone: values.phone || null,
    email: values.email || null,
  }
  if (isEditing.value) {
    pendingPayload.value = payload
    showConfirmAlert.value = true
  } else {
    emit('save', payload)
  }
})

function confirmSave() {
  showConfirmAlert.value = false
  if (pendingPayload.value) {
    emit('save', pendingPayload.value)
    pendingPayload.value = null
  }
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEditing ? 'Edit Data Orang Tua' : 'Tambah Data Orang Tua' }}
        </DialogTitle>
        <DialogDescription>
          {{
            isEditing
              ? 'Perbarui informasi data orang tua siswa.'
              : 'Masukkan informasi data orang tua baru.'
          }}
        </DialogDescription>
      </DialogHeader>

      <ScrollArea class="max-h-[70vh]">
        <DialogBody>
          <form
            id="parent-form"
            class="space-y-4"
            @submit.prevent="onSubmit"
          >
            <ParentFormFields
              :form-error="formError"
              :can-read-occupations="canReadOccupations"
              :occupation-options="occupationOptions"
              :fallback-occupation-name="editData?.occupation?.name ?? '-'"
            />
          </form>
        </DialogBody>
      </ScrollArea>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="parent-form"
          :disabled="isSaving || (!isEditing && !canReadOccupations)"
        >
          {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <AlertDialog v-model:open="showConfirmAlert">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Konfirmasi Perubahan</AlertDialogTitle>
        <AlertDialogDescription>
          Apakah Anda yakin ingin menyimpan perubahan data orang tua ini?
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <AlertDialogAction @click="confirmSave">Ya, Simpan</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
