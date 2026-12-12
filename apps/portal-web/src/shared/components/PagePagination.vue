<script setup lang="ts">
import { computed } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computeTotalPages } from '@/shared/api/pagination'

const props = defineProps<{
  page: number
  total: number
  limit: number
}>()

const emit = defineEmits<{
  'update:page': [page: number]
}>()

const totalPages = computed(() => computeTotalPages(props.total, props.limit))

function goTo(next: number) {
  if (next < 1 || next > totalPages.value) return
  emit('update:page', next)
}
</script>

<template>
  <nav
    v-if="totalPages > 1"
    class="flex items-center justify-center gap-4"
    aria-label="Navigasi halaman"
  >
    <Button
      variant="outline"
      size="sm"
      :disabled="page <= 1"
      @click="goTo(page - 1)"
    >
      Sebelumnya
    </Button>
    <span class="text-sm text-muted-foreground">
      Halaman {{ page }} dari {{ totalPages }}
    </span>
    <Button
      variant="outline"
      size="sm"
      :disabled="page >= totalPages"
      @click="goTo(page + 1)"
    >
      Berikutnya
    </Button>
  </nav>
</template>
