<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { isOutageMessage } from '@mts241alikhlash/web-shared/utils/service-error'

defineProps<{
  subject: string
  error: string
  loading: boolean
}>()

const emit = defineEmits<{
  retry: []
}>()
</script>

<template>
  <ServiceUnavailable
    v-if="isOutageMessage(error)"
    class="mx-4"
    :subject="subject"
    :message="error"
    :retry="() => emit('retry')"
    :is-retrying="loading"
  />
  <div
    v-else
    class="m-4 space-y-3 rounded-md border p-4"
    role="alert"
  >
    <p class="text-control">{{ error }}</p>
    <Button
      variant="outline"
      @click="emit('retry')"
    >
      Coba lagi
    </Button>
  </div>
</template>
