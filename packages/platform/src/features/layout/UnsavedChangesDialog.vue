<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { ref } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

const props = defineProps<{ isDirty: () => boolean }>()

const open = ref(false)
let answer: ((canLeave: boolean) => void) | null = null

function settle(canLeave: boolean) {
  open.value = false
  answer?.(canLeave)
  answer = null
}

onBeforeRouteLeave(() => {
  settle(false)
  if (!props.isDirty()) return true
  open.value = true
  return new Promise<boolean>((resolve) => {
    answer = resolve
  })
})
</script>

<template>
  <ConfirmDialog
    :open="open"
    title="Tinggalkan halaman ini?"
    description="Ada perubahan yang belum disimpan."
    confirm-label="Tinggalkan"
    cancel-label="Tetap di Halaman"
    destructive
    @update:open="settle(false)"
    @confirm="settle(true)"
  />
</template>
