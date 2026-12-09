<script setup lang="ts">
import { Clock, Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  canCreate: boolean
}>()

const emit = defineEmits<{
  createTardiness: []
  createViolation: []
}>()
</script>

<template>
  <div
    v-if="canCreate"
    class="flex flex-wrap items-center gap-2"
  >
    <Button
      type="button"
      variant="outline"
      data-testid="add-tardiness-button"
      @click="emit('createTardiness')"
    >
      <Clock aria-hidden="true" />
      Catat Kesiangan
    </Button>
    <Button
      type="button"
      data-testid="add-violation-button"
      @click="emit('createViolation')"
    >
      <Plus aria-hidden="true" />
      Catat Pelanggaran
    </Button>
  </div>
</template>
