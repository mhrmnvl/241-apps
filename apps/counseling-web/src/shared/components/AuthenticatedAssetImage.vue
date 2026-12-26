<script setup lang="ts">
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useCounselingAttachment } from '@/shared/api/useCounselingAttachment'

const props = withDefaults(
  defineProps<{
    attachmentId: string | null | undefined
    alt: string
    imgClass?: string
    fallbackText?: string
    showLoading?: boolean
  }>(),
  {
    imgClass: 'max-h-20 w-auto object-contain',
    fallbackText: '',
    showLoading: false,
  },
)

const { url, loading, error } = useCounselingAttachment(
  () => props.attachmentId,
)
</script>

<template>
  <Skeleton
    v-if="showLoading && loading"
    :class="imgClass"
  />
  <img
    v-else-if="url"
    :src="url"
    :alt="alt"
    :class="imgClass"
  />
  <span
    v-else-if="error"
    class="text-xs text-muted-foreground"
  >
    {{ fallbackText || `${alt} gagal dimuat` }}
  </span>
</template>
