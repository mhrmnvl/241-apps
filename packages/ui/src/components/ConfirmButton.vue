<script setup lang="ts">
import { ref } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import ConfirmDialog from './ConfirmDialog.vue'

defineOptions({ inheritAttrs: false })

defineProps<{
  title: string
  description: string
  confirmLabel: string
}>()

const emit = defineEmits<{ confirm: [] }>()

const isAsking = ref(false)

function run() {
  isAsking.value = false
  emit('confirm')
}
</script>

<template>
  <Button
    type="button"
    v-bind="$attrs"
    @click="isAsking = true"
  >
    <slot />
  </Button>
  <ConfirmDialog
    v-if="isAsking"
    open
    :title="title"
    :description="description"
    :confirm-label="confirmLabel"
    @update:open="isAsking = false"
    @confirm="run"
  />
</template>
