<script setup lang="ts">
import { ConfirmButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  replaces: string | null
  disabled: boolean
}>()

const emit = defineEmits<{ fill: [] }>()
</script>

<template>
  <ConfirmButton
    v-if="replaces"
    variant="outline"
    :disabled="disabled"
    title="Ganti dengan isi contoh?"
    :description="`${replaces} di formulir ini akan diganti dengan contoh. Situs belum berubah sampai Anda menyimpan draf lalu menerbitkannya.`"
    confirm-label="Ganti dengan contoh"
    @confirm="emit('fill')"
  >
    Isi contoh
  </ConfirmButton>
  <Button
    v-else
    type="button"
    variant="outline"
    :disabled="disabled"
    @click="emit('fill')"
  >
    Isi contoh
  </Button>
</template>
