<script setup lang="ts">
import { ArrowLeft } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import LandingView from './LandingView.vue'
</script>

<template>
  <LandingView mode="draft">
    <template #banner-action>
      <RouterLink
        to="/admin/landing"
        class="inline-flex items-center gap-1 rounded-md border border-warning/40 bg-background px-3 py-1 text-xs font-medium text-foreground hover:bg-muted"
      >
        <ArrowLeft
          class="size-3.5"
          aria-hidden="true"
        />
        Kembali ke Pengaturan
      </RouterLink>
    </template>
  </LandingView>
</template>
