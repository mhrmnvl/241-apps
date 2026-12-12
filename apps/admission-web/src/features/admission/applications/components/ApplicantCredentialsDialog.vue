<script setup lang="ts">
import { Check, Copy } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { ref, useId, watch } from 'vue'
import { toast } from 'vue-sonner'
import type { ApplicantCredentials } from '../types'

const props = defineProps<{
  open: boolean
  credentials: ApplicantCredentials | null
}>()

const emit = defineEmits<{ 'update:open': [open: boolean]; fill: [] }>()

const copied = ref(false)
const registrationId = useId()
const emailId = useId()
const passwordId = useId()

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) copied.value = false
  },
)

async function copyCredentials(): Promise<void> {
  if (!props.credentials) return
  const text = `No. Pendaftaran: ${props.credentials.registrationNumber}\nEmail: ${props.credentials.email}\nKata Sandi: ${props.credentials.password}`
  try {
    await navigator.clipboard.writeText(text)
    copied.value = true
    toast.success('Kredensial disalin.')
  } catch {
    toast.error('Tidak dapat menyalin. Salin secara manual.')
  }
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Akun Pendaftar Dibuat</DialogTitle>
        <DialogDescription>
          Serahkan kredensial berikut kepada pendaftar. Kata sandi hanya
          ditampilkan sekali.
        </DialogDescription>
      </DialogHeader>

      <div
        v-if="credentials"
        class="dialog-body min-h-0 space-y-4 overflow-y-auto"
      >
        <div class="space-y-2">
          <FloatingLabelField
            label="Nomor Pendaftaran"
            :for="registrationId"
            floating
          >
            <Input
              :id="registrationId"
              :model-value="credentials.registrationNumber"
              readonly
            />
          </FloatingLabelField>
          <FloatingLabelField
            label="Email"
            :for="emailId"
            floating
          >
            <Input
              :id="emailId"
              :model-value="credentials.email"
              readonly
            />
          </FloatingLabelField>
          <FloatingLabelField
            label="Kata Sandi"
            :for="passwordId"
            floating
          >
            <Input
              :id="passwordId"
              :model-value="credentials.password"
              readonly
            />
          </FloatingLabelField>
        </div>
        <Button
          type="button"
          variant="outline"
          class="w-full"
          @click="copyCredentials"
        >
          <component
            :is="copied ? Check : Copy"
            class="size-4"
          />
          {{ copied ? 'Tersalin' : 'Salin semua kredensial' }}
        </Button>
      </div>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Nanti Saja
        </Button>
        <Button
          type="button"
          @click="emit('fill')"
        >
          Isi Formulir
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
