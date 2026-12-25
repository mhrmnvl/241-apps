<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'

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
  <FormDialog
    :open="open"
    title="Proses jadi santri"
    :description="`${selectedCount} pendaftar akan diproses menjadi santri dan akunnya menjadi akun santri.`"
    submit-label="Proses jadi santri"
    submitting-label="Memproses..."
    :submitting="acting"
    data-test="process-form"
    @update:open="(next) => !next && emit('close')"
    @submit="emit('confirm')"
  >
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
  </FormDialog>
</template>
