<script setup lang="ts">
import { computed, ref, watch } from 'vue'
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'

const props = defineProps<{
  open: boolean
  initialReason: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: [reason: string]
}>()

const reason = ref('')

const open = computed({
  get: () => props.open,
  set: (v: boolean) => emit('update:open', v),
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) reason.value = props.initialReason
  },
)
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Alasan Tidak Lulus</DialogTitle>
        <DialogDescription>
          Catat alasan siswa tidak diikutkan dalam kelulusan kali ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <FloatingLabelField
          label="Alasan / Catatan"
          for="graduation-decline-reason"
          :has-value="Boolean(reason)"
        >
          <Textarea
            id="graduation-decline-reason"
            v-model="reason"
            placeholder="Contoh: Nilai belum lengkap / tidak memenuhi syarat..."
            rows="3"
            class="resize-none"
          />
        </FloatingLabelField>
      </DialogBody>

      <DialogFooter standard>
        <Button
          variant="outline"
          size="sm"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          variant="destructive"
          size="sm"
          @click="emit('confirm', reason)"
        >
          Tandai Tidak Lulus
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
