<script setup lang="ts">
defineProps<{ title: string }>()
</script>

<template>
  <header class="landing-inner-head landing-page-heading">
    <h1 class="marker-title">{{ title }}</h1>
    <slot />
  </header>
</template>

<style src="../styles/landing-inner.css"></style>

<style scoped>
.landing-page-heading {
  align-items: center;
}

.landing-page-heading :deep(img) {
  flex: none;
  width: clamp(6rem, 11vw, 10rem);
  height: clamp(4rem, 8vw, 6.5rem);
  object-fit: contain;
  object-position: right bottom;
}

@media (max-width: 767px) {
  .landing-page-heading :deep(.inner-drawing-wide) {
    --inner-drawing-width: 7.25rem;
  }

  .landing-page-heading :deep(img) {
    width: var(--inner-drawing-width, 5rem);
    height: 4.5rem;
  }
}
</style>
