<script setup lang="ts">
defineProps<{
  previewSrc: string | null
  label: string
  loading: boolean
  error: boolean
}>()
</script>

<template>
  <div
    class="flex aspect-[3/2] w-36 shrink-0 items-center justify-center overflow-hidden rounded-md border bg-muted/30"
  >
    <img
      v-if="previewSrc"
      :src="previewSrc"
      :alt="label"
      width="144"
      height="96"
      class="size-full object-cover"
    />
    <span
      v-else-if="loading"
      role="status"
      class="px-2 text-center text-xs text-muted-foreground"
    >
      Memuat foto…
    </span>
    <span
      v-else-if="error"
      role="alert"
      class="px-2 text-center text-xs text-destructive"
    >
      Foto pratinjau gagal dimuat
    </span>
    <span
      v-else
      class="px-2 text-center text-xs text-muted-foreground"
    >
      Belum ada foto
    </span>
  </div>
</template>
