<script setup lang="ts">
import { ref } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'
import { ConfirmDialog } from '@mts241alikhlash/ui'

const props = defineProps<{ hasChanges: boolean }>()

const open = ref(false)
let answer: ((leave: boolean) => void) | null = null

function decide(leave: boolean) {
  open.value = false
  answer?.(leave)
  answer = null
}

onBeforeRouteLeave(() => {
  if (!props.hasChanges) return true
  answer?.(false)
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
    description="Perubahan yang belum disimpan akan hilang."
    confirm-label="Tinggalkan"
    destructive
    @update:open="(value) => !value && decide(false)"
    @confirm="decide(true)"
  />
</template>
