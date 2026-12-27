<script setup lang="ts">
import { onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { signInTarget, ssoService } from '../services/ssoService'

const route = useRoute()

onMounted(() => {
  void ssoService.startSignIn(signInTarget(route.query))
})
</script>

<template>
  <div class="flex min-h-svh items-center justify-center p-6">
    <p class="text-sm text-muted-foreground">Mengalihkan ke halaman masuk…</p>
  </div>
</template>
