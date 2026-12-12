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
  open: boolean
  action: 'publish' | 'discard'
  busy: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <AlertDialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {{
            action === 'publish'
              ? 'Terbitkan profil madrasah?'
              : 'Buang semua perubahan draf?'
          }}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {{
            action === 'publish'
              ? 'Semua konten draf yang sudah disimpan akan langsung tayang di halaman utama situs madrasah.'
              : 'Draf yang belum diterbitkan akan dihapus dan digantikan oleh versi terakhir yang sudah terbit.'
          }}
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <AlertDialogAction
          data-test="confirm-profile-action"
          :disabled="busy"
          @click="emit('confirm')"
        >
          {{ action === 'publish' ? 'Terbitkan sekarang' : 'Buang sekarang' }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
