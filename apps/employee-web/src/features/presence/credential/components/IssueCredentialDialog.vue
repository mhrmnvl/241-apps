<script setup lang="ts">
import { toRef } from 'vue'
import { AlertTriangle, Check, Copy } from '@lucide/vue'
import { AppCombobox } from '@mts241alikhlash/ui'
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
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useIssueCredentialForm } from '../composables/useIssueCredentialForm'
import type { CredentialWithCode, IssueCredentialInput } from '../types'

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

const form = useIssueCredentialForm({
  open: toRef(props, 'open'),
  lastIssued: toRef(props, 'lastIssued'),
  onSubmit: (payload) => emit('submit', payload),
  onClearIssued: () => emit('clearIssued'),
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !isSaving && emit('update:open', value)"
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
                @click="void form.copyCode()"
              >
                <Check
                  v-if="form.copied.value"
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
          @submit.prevent="form.submit"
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
                :options="form.comboboxOptions.value"
                :placeholder="form.comboboxPlaceholder.value"
                :search-placeholder="form.comboboxSearchPlaceholder.value"
                empty-text="Data tidak ditemukan."
                :disabled="form.loadingPersons.value"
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
          :disabled="isSaving"
          @click="emit('update:open', false)"
        >
          {{ lastIssued ? 'Selesai' : 'Batal' }}
        </Button>
        <Button
          v-if="!lastIssued"
          type="submit"
          form="issue-credential-form"
          :disabled="isSaving || form.loadingPersons.value"
        >
          {{ isSaving ? 'Menerbitkan...' : 'Terbitkan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
