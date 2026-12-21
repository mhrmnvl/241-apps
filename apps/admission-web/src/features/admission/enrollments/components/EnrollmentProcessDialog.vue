<script setup lang="ts">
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

defineProps<{
  open: boolean
  selectedCount: number
  nisnError: string
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(next) => !next && emit('close')"
  >
    <DialogContent size="md">
      <form
        data-test="process-form"
        class="flex flex-1 flex-col justify-between"
        @submit.prevent="emit('confirm')"
      >
        <DialogHeader standard>
          <DialogTitle>Proses jadi santri</DialogTitle>
          <DialogDescription>
            {{ selectedCount }} pendaftar akan diproses menjadi santri dan
            akunnya menjadi akun santri.
          </DialogDescription>
        </DialogHeader>
        <DialogBody class="space-y-4">
          <div class="space-y-1 rounded-lg border bg-muted/10 p-3 text-control">
            <p class="font-medium text-foreground">
              {{ selectedCount }} pendaftar dipilih
            </p>
            <p class="text-muted-foreground">
              Semua pendaftar terpilih akan diproses menjadi santri dan akunnya
              otomatis menjadi akun santri.
            </p>
          </div>
          <Alert
            v-if="nisnError"
            variant="destructive"
          >
            <AlertDescription>{{ nisnError }}</AlertDescription>
          </Alert>
        </DialogBody>
        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="acting"
            @click="emit('close')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="acting"
          >
            {{ acting ? 'Memproses…' : 'Proses jadi santri' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
