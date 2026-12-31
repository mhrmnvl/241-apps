<script setup lang="ts">
import { Eye, EyeOff } from '@lucide/vue'
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'

defineProps<{ isMarking: boolean; title: string; description: string }>()
const emit = defineEmits<{ setPublic: [isPublic: boolean] }>()
const isOpen = ref(false)
</script>

<template>
  <Button
    type="button"
    variant="outline"
    size="sm"
    :disabled="isMarking"
    @click="isOpen = true"
  >
    <Eye class="size-4" />
    Tampilkan di Situs
  </Button>
  <Button
    type="button"
    variant="outline"
    size="sm"
    :disabled="isMarking"
    @click="emit('setPublic', false)"
  >
    <EyeOff class="size-4" />
    Sembunyikan dari Situs
  </Button>
  <ConfirmDialog
    v-model:open="isOpen"
    :title="title"
    :description="description"
    :confirm-label="isMarking ? 'Menyimpan...' : 'Tampilkan'"
    :busy="isMarking"
    @confirm="emit('setPublic', true)"
  />
</template>
