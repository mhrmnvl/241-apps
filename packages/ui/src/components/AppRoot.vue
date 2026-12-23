<script setup lang="ts">
import ErrorBoundary from './ErrorBoundary.vue'
import { Toaster } from './ui/sonner'
</script>

<template>
  <ErrorBoundary>
    <router-view />
  </ErrorBoundary>
  <Toaster
    rich-colors
    position="bottom-right"
  />
</template>
