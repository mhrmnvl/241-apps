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
  issueOpen: boolean
  deleteOpen: boolean
  subject: string
  issuing?: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  'update:issueOpen': [value: boolean]
  'update:deleteOpen': [value: boolean]
  confirmIssue: []
  confirmDelete: []
}>()
</script>

<template>
  <AlertDialog
    :open="issueOpen"
    @update:open="emit('update:issueOpen', $event)"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Terbitkan Surat Resmi?</AlertDialogTitle>
        <AlertDialogDescription>
          Nomor surat resmi akan diberikan secara otomatis dan isi draf surat
          serta lampirannya tidak dapat diubah lagi setelah terbit.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:issueOpen', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="issuing"
          @click="emit('confirmIssue')"
        >
          {{ issuing ? 'Menerbitkan...' : 'Ya, Terbitkan' }}
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>

  <AlertDialog
    :open="deleteOpen"
    @update:open="emit('update:deleteOpen', $event)"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Hapus Draf Surat?</AlertDialogTitle>
        <AlertDialogDescription>
          Draf "{{ subject }}" akan dihapus permanen.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:deleteOpen', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          variant="destructive"
          :disabled="deleting"
          @click="emit('confirmDelete')"
        >
          {{ deleting ? 'Menghapus...' : 'Hapus Draf' }}
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
