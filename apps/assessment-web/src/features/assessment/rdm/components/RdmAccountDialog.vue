<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { AlertCircle, Loader2, Save } from '@lucide/vue'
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
import { toast } from 'vue-sonner'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import type { RdmAccountFormValues } from '../schemas/rdmAccountSchema'
import RdmAccountForm from './RdmAccountForm.vue'

const props = defineProps<{
  hasAccount: boolean
  initialUsername?: string | null
  verified: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const queryClient = useQueryClient()
const saveError = ref<string | null>(null)

watch(open, (isOpen) => {
  if (isOpen) saveError.value = null
})

const saveMutation = useMutation({
  mutationFn: (values: RdmAccountFormValues) =>
    rdmApi.saveAccount({
      username: values.username.trim(),
      password: values.password,
    }),
  onSuccess: async () => {
    saveError.value = null
    open.value = false
    toast.success('Akun RDM berhasil disimpan dan diverifikasi.')
    await queryClient.invalidateQueries({ queryKey: rdmKeys.account() })
  },
  onError: (err) => {
    saveError.value = readServiceError(err, 'Gagal menyimpan akun RDM.')
  },
})
</script>

<template>
  <Dialog
    v-model:open="open"
    :busy="saveMutation.isPending.value"
  >
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ props.hasAccount ? 'Ubah Akun RDM' : 'Atur Akun RDM' }}
        </DialogTitle>
        <DialogDescription>
          Masukkan username dan kata sandi akun RDM untuk mengirim nilai secara
          langsung.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <RdmAccountForm
          :initial-username="props.initialUsername"
          :verified="props.verified"
          @submit="(values) => saveMutation.mutate(values)"
        />

        <Alert
          v-if="saveError"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>{{ saveError }}</AlertDescription>
        </Alert>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="saveMutation.isPending.value"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="rdm-account-form"
          :disabled="saveMutation.isPending.value"
        >
          <Loader2
            v-if="saveMutation.isPending.value"
            class="animate-spin"
          />
          <Save v-else />
          {{ saveMutation.isPending.value ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
