<script setup lang="ts">
import { ref, watch } from 'vue'
import { CheckCircle2, Copy } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody, DialogFooter } from '@mts241alikhlash/ui/dialog'
import type { OutgoingLetter } from '../types'

const props = defineProps<{
  reservedLetter: OutgoingLetter
}>()

const emit = defineEmits<{
  close: []
  openEditor: [id: string]
}>()

const copied = ref(false)

watch(
  () => props.reservedLetter.id,
  () => {
    copied.value = false
  },
)

async function copyNumber(): Promise<void> {
  const num = props.reservedLetter.letterNumber
  if (!num) return
  try {
    await navigator.clipboard.writeText(num)
    copied.value = true
    toast.success('Nomor surat disalin.')
  } catch {
    toast.error('Gagal menyalin nomor surat.')
  }
}
</script>

<template>
  <DialogBody class="space-y-3">
    <Alert class="border-success/30 bg-success/10 text-success">
      <CheckCircle2 class="size-4" />
      <AlertTitle>Nomor Surat Berhasil Dipesan</AlertTitle>
      <AlertDescription class="space-y-2">
        <p class="text-md font-semibold tabular-nums">
          {{ reservedLetter.letterNumber }}
        </p>
        <Button
          type="button"
          variant="outline"
          size="xs"
          @click="() => void copyNumber()"
        >
          <Copy aria-hidden="true" />
          {{ copied ? 'Tersalin' : 'Salin Nomor' }}
        </Button>
      </AlertDescription>
    </Alert>
  </DialogBody>

  <DialogFooter
    standard
    class="justify-between"
  >
    <Button
      type="button"
      variant="outline"
      @click="emit('close')"
    >
      Tutup
    </Button>
    <Button
      type="button"
      @click="emit('openEditor', reservedLetter.id)"
    >
      Lengkapi Isi Surat
    </Button>
  </DialogFooter>
</template>
