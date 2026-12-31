<script setup lang="ts">
import { ConfirmButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'

defineProps<{ disabled: boolean }>()

const emit = defineEmits<{ load: [] }>()
</script>

<template>
  <Alert variant="warning">
    <AlertTitle>Profil ini sudah diubah orang lain</AlertTitle>
    <AlertDescription class="space-y-3">
      <p>
        Isian Anda belum tersimpan dan masih ada di halaman ini. Salin dulu yang
        ingin dipakai, lalu muat versi terbaru.
      </p>
      <ConfirmButton
        variant="outline"
        :disabled="disabled"
        title="Muat versi terbaru?"
        description="Isian yang belum tersimpan di halaman ini akan diganti dengan versi terbaru."
        confirm-label="Muat dan ganti"
        @confirm="emit('load')"
      >
        Muat versi terbaru
      </ConfirmButton>
    </AlertDescription>
  </Alert>
</template>
