<script setup lang="ts">
defineProps<{ title: string }>()
</script>

<template>
  <header class="page-head">
    <slot name="lead" />
    <h1 class="landing-heading">{{ title }}</h1>
    <slot />
  </header>
</template>
