<script setup lang="ts">
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  open: boolean
  planName?: string | null
  submitting: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <AlertDialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <AlertDialogContent>
      <div
        class="space-y-4"
        data-testid="approve-budget-dialog"
      >
        <AlertDialogHeader>
          <AlertDialogTitle>Setujui Rencana Anggaran RAPBM?</AlertDialogTitle>
          <AlertDialogDescription>
            Rencana anggaran <strong>{{ planName }}</strong> akan diaktifkan.
            Rencana berstatus Disetujui sebelumnya pada tahun ajaran yang sama
            akan otomatis berstatus Digantikan (SUPERSEDED).
          </AlertDialogDescription>
        </AlertDialogHeader>

        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="button"
            :disabled="submitting"
            data-testid="confirm-approve-budget-button"
            @click="emit('confirm')"
          >
            {{ submitting ? 'Menyetujui...' : 'Setujui & Aktifkan' }}
          </Button>
        </AlertDialogFooter>
      </div>
    </AlertDialogContent>
  </AlertDialog>
</template>
