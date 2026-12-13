<script setup lang="ts">
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'

defineProps<{
  canRead: boolean
  isPending: boolean
  isError: boolean
  hasAccountMeta: boolean
}>()

const emit = defineEmits<{
  back: []
  refetch: []
}>()
</script>

<template>
  <Alert
    v-if="!canRead"
    variant="destructive"
    role="alert"
    class="shrink-0"
  >
    <AlertTitle>Akses detail tabungan ditolak</AlertTitle>
    <AlertDescription class="flex items-center justify-between gap-2">
      <span>
        Anda memerlukan izin finance-savings.read untuk melihat mutasi tabungan
        santri.
      </span>
      <Button
        type="button"
        variant="outline"
        @click="emit('back')"
      >
        Kembali ke Tabungan
      </Button>
    </AlertDescription>
  </Alert>

  <div
    v-else-if="isPending"
    class="shrink-0 space-y-3"
  >
    <Skeleton class="h-20 w-full" />
    <Skeleton class="h-48 w-full" />
  </div>

  <Alert
    v-else-if="isError && !hasAccountMeta"
    variant="destructive"
    role="alert"
    class="shrink-0"
  >
    <AlertTitle>Gagal memuat detail tabungan santri</AlertTitle>
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>
        Data rekening tabungan santri tidak ditemukan atau gagal diambil.
      </span>
      <div class="flex gap-2">
        <Button
          type="button"
          variant="outline"
          @click="emit('back')"
        >
          Kembali ke Tabungan
        </Button>
        <Button
          type="button"
          variant="outline"
          @click="emit('refetch')"
        >
          Muat Ulang
        </Button>
      </div>
    </AlertDescription>
  </Alert>

  <Alert
    v-else-if="isError && hasAccountMeta"
    variant="destructive"
    role="alert"
    class="shrink-0"
  >
    <AlertTitle>Gagal memperbarui daftar mutasi tabungan</AlertTitle>
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>Terjadi gangguan saat menyaring atau memuat mutasi.</span>
      <Button
        type="button"
        variant="outline"
        @click="emit('refetch')"
      >
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>
</template>
