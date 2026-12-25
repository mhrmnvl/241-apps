<script setup lang="ts">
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

defineProps<{
  open: boolean
  totalCount: number
  scoredCount: number
  unscoredCount: number
  notedCount: number
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    :busy="isSaving"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Konfirmasi Simpan Nilai</DialogTitle>
        <DialogDescription>
          Ringkasan jumlah siswa yang sudah dan belum dinilai sebelum disimpan.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <dl class="grid grid-cols-2 gap-3">
          <div
            class="flex flex-col gap-0.5 rounded-md border bg-muted/30 px-4 py-2"
          >
            <dt class="text-control text-muted-foreground">Total Siswa</dt>
            <dd class="text-xl font-semibold">{{ totalCount }}</dd>
          </div>
          <div
            class="flex flex-col gap-0.5 rounded-md border bg-muted/30 px-4 py-2"
          >
            <dt class="text-control text-muted-foreground">Sudah Dinilai</dt>
            <dd class="text-xl font-semibold text-success">
              {{ scoredCount }}
            </dd>
          </div>
          <div
            class="flex flex-col gap-0.5 rounded-md border bg-muted/30 px-4 py-2"
          >
            <dt class="text-control text-muted-foreground">Belum Dinilai</dt>
            <dd
              class="text-xl font-semibold"
              :class="unscoredCount > 0 ? 'text-warning' : ''"
            >
              {{ unscoredCount }}
            </dd>
          </div>
          <div
            class="flex flex-col gap-0.5 rounded-md border bg-muted/30 px-4 py-2"
          >
            <dt class="text-control text-muted-foreground">Catatan</dt>
            <dd class="text-xl font-semibold">{{ notedCount }}</dd>
          </div>
        </dl>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          :disabled="isSaving"
          @click="emit('confirm')"
        >
          {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
