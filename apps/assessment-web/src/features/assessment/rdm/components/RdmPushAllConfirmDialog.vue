<script setup lang="ts">
import { useId } from 'vue'
import { Send } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'

defineProps<{ running: boolean }>()

const open = defineModel<boolean>('open', { required: true })
const resend = defineModel<boolean>('resend', { required: true })
const emit = defineEmits<{ confirm: [] }>()

const resendId = `${useId()}-resend`
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Kirim Nilai ke RDM</DialogTitle>
        <DialogDescription>
          Konfirmasi pengiriman nilai semester terpilih ke RDM.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-3">
        <p class="text-muted-foreground">
          Semua nilai kelas yang sudah siap pada semester terpilih akan dikirim
          ke RDM.
        </p>
        <label
          :for="resendId"
          class="flex cursor-pointer items-center gap-3 rounded-md border p-3 transition-colors hover:bg-muted/30 has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-primary/5"
        >
          <Checkbox
            :id="resendId"
            v-model="resend"
            :disabled="running"
          />
          <span class="font-medium">Kirim ulang yang sudah terkirim</span>
        </label>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="running"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="running"
          @click="emit('confirm')"
        >
          <Send />
          Kirim
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
