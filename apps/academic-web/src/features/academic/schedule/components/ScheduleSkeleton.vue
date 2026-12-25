<script setup lang="ts">
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
</script>

<template>
  <div class="space-y-4 rounded-md border p-4">
    <div class="flex gap-4 border-b pb-4">
      <Skeleton
        v-for="i in 6"
        :key="i"
        class="h-6 flex-1"
      />
    </div>
    <Skeleton
      v-for="i in 8"
      :key="i"
      class="h-9 w-full"
    />
  </div>
</template>
