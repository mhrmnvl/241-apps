<script setup lang="ts">
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import AddPaymentForm from './AddPaymentForm.vue'

defineProps<{
  open: boolean
  initialApplicationId?: string | null
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; saved: [] }>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Catat Pembayaran</DialogTitle>
        <DialogDescription>
          Catat bukti transfer pendaftar oleh panitia dan verifikasi langsung.
        </DialogDescription>
      </DialogHeader>
      <div class="dialog-body min-h-0 flex-1 overflow-y-auto">
        <AddPaymentForm
          :active="open"
          :initial-application-id="initialApplicationId"
          @saved="emit('saved')"
          @cancel="emit('update:open', false)"
        />
      </div>
    </DialogContent>
  </Dialog>
</template>
