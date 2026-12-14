<script setup lang="ts">
import { Loader2, Save } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { CardFooter } from '@mts241alikhlash/ui/card'

defineProps<{
  visible: boolean
  undecidedCount: number
  isSaving: boolean
  loading: boolean
}>()

const emit = defineEmits<{ save: [] }>()
</script>

<template>
  <CardFooter
    v-if="visible"
    class="justify-between"
  >
    <p
      v-if="undecidedCount > 0"
      class="text-control text-warning"
    >
      {{ undecidedCount }} siswa belum dipastikan kehadirannya
    </p>
    <span v-else />
    <Button
      :disabled="isSaving || loading"
      @click="emit('save')"
    >
      <Loader2
        v-if="isSaving"
        class="size-4 animate-spin"
      />
      <Save
        v-else
        class="size-4"
      />
      Simpan Kehadiran
    </Button>
  </CardFooter>
  <CardFooter
    v-else
    plain
  />
</template>
