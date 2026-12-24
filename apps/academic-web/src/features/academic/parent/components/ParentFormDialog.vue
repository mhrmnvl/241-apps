<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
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
import type { CreateParentPayload, Parent, UpdateParentPayload } from '../types'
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
  create: [data: CreateParentPayload]
  update: [data: UpdateParentPayload]
}>()

const showConfirmAlert = ref(false)
const pendingPayload = ref<UpdateParentPayload | null>(null)
const isEditing = computed(() => Boolean(props.editData))
const hidePersonal = computed(
  () => isEditing.value && !props.editData?.personal,
)

const open = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
})

const occupationOptions = computed<ComboboxOption[]>(() =>
  props.occupations.map((o) => ({ value: o.id, label: o.name })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(
    parentFormSchema(() => props.editData?.personal),
  ),
  initialValues: {
    name: '',
    occupationId: '',
    income: '' as const,
    personal: { nik: '', birthPlace: '', birthDate: '', phone: '', email: '' },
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
          occupationId: data.occupationId,
          income: data.income ?? '',
          personal: data.personal
            ? {
                ...data.personal,
                phone: data.personal.phone ?? '',
                email: data.personal.email ?? '',
              }
            : undefined,
        },
      })
    } else {
      resetForm()
    }
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  const visible = {
    name: values.name,
    occupationId: values.occupationId,
    income: values.income || null,
  }
  const personal = values.personal && {
    ...values.personal,
    phone: values.personal.phone || null,
    email: values.personal.email || null,
  }
  if (isEditing.value) {
    pendingPayload.value = { ...visible, ...personal }
    showConfirmAlert.value = true
  } else if (personal) {
    emit('create', { ...visible, ...personal })
  }
})

function confirmSave() {
  showConfirmAlert.value = false
  if (pendingPayload.value) {
    emit('update', pendingPayload.value)
    pendingPayload.value = null
  }
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEditing ? 'Ubah Data Orang Tua' : 'Tambah Data Orang Tua' }}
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
              :hide-personal="hidePersonal"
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

  <ConfirmDialog
    v-model:open="showConfirmAlert"
    title="Konfirmasi Perubahan"
    description="Apakah Anda yakin ingin menyimpan perubahan data orang tua ini?"
    confirm-label="Ya, Simpan"
    @confirm="confirmSave"
  />
</template>
