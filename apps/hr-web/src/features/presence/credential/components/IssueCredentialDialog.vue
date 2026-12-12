<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { AlertTriangle, Check, Copy } from '@lucide/vue'
import { AppCombobox, type ComboboxOption } from '@mts241alikhlash/ui'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  useEmployeeLookup,
  useStudentLookup,
} from '@/features/lookup/composables/useLookups'
import { issueCredentialTypedSchema } from '../schemas/credentialSchema'
import type {
  CredentialWithCode,
  IssueCredentialInput,
  PresenceSubjectType,
} from '../types'

const props = defineProps<{
  open: boolean
  isSaving: boolean
  lastIssued: CredentialWithCode | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: IssueCredentialInput]
  clearIssued: []
}>()

const copied = ref(false)
const studentsQuery = useStudentLookup()
const employeesQuery = useEmployeeLookup()

const { handleSubmit, resetForm, setFieldValue, values } = useForm({
  validationSchema: issueCredentialTypedSchema,
  initialValues: {
    subjectType: 'STUDENT' as PresenceSubjectType,
    userId: '',
  },
})

const subjectType = computed(() => values.subjectType ?? 'STUDENT')
const loadingPersons = computed(() =>
  subjectType.value === 'STUDENT'
    ? studentsQuery.isPending.value
    : employeesQuery.isPending.value,
)

const comboboxOptions = computed<ComboboxOption[]>(() => {
  const list =
    subjectType.value === 'STUDENT'
      ? (studentsQuery.data.value ?? [])
      : (employeesQuery.data.value ?? [])
  return list.map((person) => ({ value: person.userId, label: person.name }))
})

watch(subjectType, () => {
  setFieldValue('userId', '')
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      resetForm()
      copied.value = false
      emit('clearIssued')
    }
  },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', { userId: form.userId, subjectType: form.subjectType })
})

async function copyCode() {
  if (!props.lastIssued) return
  await navigator.clipboard.writeText(props.lastIssued.code)
  copied.value = true
  toast.success('Kode disalin.')
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Terbitkan Kartu Presensi</DialogTitle>
        <DialogDescription>
          Pilih jenis dan pemegang kartu untuk menerbitkan kode QR baru.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="lastIssued"
          class="space-y-3"
        >
          <div
            class="flex items-start gap-2 rounded-lg border border-warning/30 bg-warning/10 p-3 text-xs text-warning"
          >
            <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
            <p>
              Kode ini hanya ditampilkan sekali. Salin atau langsung cetak
              kartunya, setelah dialog ditutup, kode tidak bisa dilihat lagi.
            </p>
          </div>
          <div class="space-y-1.5">
            <Label>Kode Kartu Presensi</Label>
            <div class="flex gap-2">
              <Input
                :model-value="lastIssued.code"
                readonly
              />
              <Button
                type="button"
                variant="outline"
                @click="void copyCode()"
              >
                <Check
                  v-if="copied"
                  class="h-4 w-4"
                />
                <Copy
                  v-else
                  class="h-4 w-4"
                />
              </Button>
            </div>
          </div>
        </div>

        <form
          v-else
          id="issue-credential-form"
          class="space-y-4"
          @submit.prevent="onSubmit"
        >
          <FloatingField
            v-slot="{ value, handleChange }"
            name="subjectType"
            label="Jenis Pemegang Kartu"
            required
          >
            <Select
              :model-value="String(value ?? 'STUDENT')"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih jenis" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="STUDENT">Siswa</SelectItem>
                <SelectItem value="EMPLOYEE">Pegawai</SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="userId"
            label="Pemegang Kartu"
            required
            always-float
          >
            <FormControl>
              <AppCombobox
                :model-value="String(value ?? '')"
                :options="comboboxOptions"
                :placeholder="
                  loadingPersons
                    ? 'Memuat data...'
                    : subjectType === 'STUDENT'
                      ? 'Pilih siswa'
                      : 'Pilih pegawai'
                "
                :search-placeholder="
                  subjectType === 'STUDENT'
                    ? 'Cari nama siswa...'
                    : 'Cari nama pegawai...'
                "
                empty-text="Data tidak ditemukan."
                :disabled="loadingPersons"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>
        </form>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          {{ lastIssued ? 'Selesai' : 'Batal' }}
        </Button>
        <Button
          v-if="!lastIssued"
          type="submit"
          form="issue-credential-form"
          :disabled="isSaving || loadingPersons"
        >
          Terbitkan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
