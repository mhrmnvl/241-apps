<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'

defineProps<{
  disabled: boolean
  submitting: boolean
  size?: 'default' | 'sm'
}>()

const emit = defineEmits<{ confirm: [] }>()
const open = ref(false)

function accept() {
  open.value = false
  emit('confirm')
}
</script>

<template>
  <Button
    :size="size"
    :disabled="disabled || submitting"
    @click="open = true"
  >
    {{ submitting ? 'Mengirim…' : 'Kirim Formulir' }}
  </Button>
  <ConfirmDialog
    v-model:open="open"
    title="Kirim formulir?"
    description="Setelah dikirim, formulir tidak dapat diubah kecuali admin meminta revisi."
    confirm-label="Kirim"
    cancel-label="Periksa lagi"
    data-test="confirm-submit"
    @confirm="accept"
  />
</template>
