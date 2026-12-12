<script setup lang="ts">
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'

defineProps<{
  action: 'publish' | 'discard'
  busy: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ confirm: [] }>()
</script>

<template>
  <AlertDialog v-model:open="open">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {{
            action === 'publish'
              ? 'Terbitkan halaman depan?'
              : 'Buang semua perubahan?'
          }}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {{
            action === 'publish'
              ? 'Semua bagian yang sudah disimpan sebagai draf langsung tampil di halaman depan untuk pengunjung.'
              : 'Draf semua bagian dihapus dan halaman kembali ke isi yang sudah terbit.'
          }}
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <AlertDialogAction
          :disabled="busy"
          @click="emit('confirm')"
        >
          {{ action === 'publish' ? 'Terbitkan sekarang' : 'Buang sekarang' }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
