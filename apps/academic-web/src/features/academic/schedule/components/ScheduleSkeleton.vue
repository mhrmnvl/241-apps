<script setup lang="ts">
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
</script>

<template>
  <div
    class="space-y-4 overflow-hidden rounded-2xl border bg-card p-4 shadow-sm"
  >
    <div class="flex flex-col justify-between gap-4 md:flex-row">
      <Skeleton class="h-8 w-48" />
      <Skeleton class="h-8 w-64" />
    </div>
    <div class="space-y-4 rounded-xl border bg-muted/10 p-4">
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
  </div>
</template>
