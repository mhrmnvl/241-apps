<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'

defineProps<{ isActive?: boolean }>()
</script>

<template>
  <Badge :variant="isActive ? 'success' : 'secondary'">
    {{ isActive ? 'Aktif' : 'Nonaktif' }}
  </Badge>
</template>
