<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'

defineProps<{
  canReview: boolean
  wroteIt: boolean
  error: string | null
  unreadableCount: number
}>()
</script>

<template>
  <Alert
    v-if="!canReview"
    class="shrink-0 grid-cols-1"
    role="status"
  >
    <AlertDescription>
      Paket ini tidak sedang menunggu tinjauan.
    </AlertDescription>
  </Alert>
  <Alert
    v-if="wroteIt && canReview"
    class="shrink-0 grid-cols-1"
    role="status"
  >
    <AlertDescription>
      Anda menyusun paket ini, jadi penyetujuan harus dilakukan orang lain. Anda
      tetap bisa mengembalikannya.
    </AlertDescription>
  </Alert>
  <Alert
    v-if="error"
    variant="destructive"
    class="shrink-0"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>{{ error }}</AlertDescription>
  </Alert>
  <Alert
    v-if="unreadableCount > 0"
    variant="destructive"
    class="shrink-0"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>
      {{ unreadableCount }} soal tidak bisa dimuat. Muat ulang halaman sebelum
      menyetujui atau mengembalikan paket.
    </AlertDescription>
  </Alert>
</template>
