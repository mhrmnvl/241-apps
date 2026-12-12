<script setup lang="ts">
import { computed } from 'vue'
import { sanitizePortalHtml } from '@/shared/utils/sanitizePortalHtml'

const props = defineProps<{
  html: string | null | undefined
}>()

const sanitized = computed(() => sanitizePortalHtml(props.html ?? ''))
</script>

<template>
  <div class="portal-prose">
    <!-- eslint-disable vue/no-v-html -- sanitized portal HTML -->
    <div v-html="sanitized" />
    <!-- eslint-enable vue/no-v-html -->
  </div>
</template>

<style scoped>
.portal-prose :deep(h2) {
  margin-top: 1.75rem;
  margin-bottom: 0.75rem;
  font-size: 1.5rem;
  font-weight: 600;
  line-height: 1.3;
}

.portal-prose :deep(h3) {
  margin-top: 1.5rem;
  margin-bottom: 0.5rem;
  font-size: 1.25rem;
  font-weight: 600;
  line-height: 1.35;
}

.portal-prose :deep(h4) {
  margin-top: 1.25rem;
  margin-bottom: 0.5rem;
  font-size: 1.125rem;
  font-weight: 600;
  line-height: 1.4;
}

.portal-prose :deep(p) {
  margin-top: 0.75rem;
  margin-bottom: 0.75rem;
  line-height: 1.75;
}

.portal-prose :deep(ul),
.portal-prose :deep(ol) {
  margin-top: 0.75rem;
  margin-bottom: 0.75rem;
  padding-left: 1.5rem;
}

.portal-prose :deep(ul) {
  list-style-type: disc;
}

.portal-prose :deep(ol) {
  list-style-type: decimal;
}

.portal-prose :deep(li) {
  margin-top: 0.25rem;
  margin-bottom: 0.25rem;
  line-height: 1.7;
}

.portal-prose :deep(blockquote) {
  margin: 1.25rem 0;
  border-left: 3px solid var(--border);
  padding-left: 1rem;
  color: var(--muted-foreground);
  font-style: italic;
}

.portal-prose :deep(a) {
  color: var(--primary);
  text-decoration: underline;
  text-underline-offset: 2px;
}

.portal-prose :deep(img) {
  margin: 1rem 0;
  max-width: 100%;
  height: auto;
  border-radius: var(--radius);
}

.portal-prose :deep(figure) {
  margin: 1.25rem 0;
}

.portal-prose :deep(figcaption) {
  margin-top: 0.5rem;
  font-size: 0.875rem;
  color: var(--muted-foreground);
}

.portal-prose :deep(hr) {
  margin: 1.5rem 0;
  border-color: var(--border);
}

.portal-prose :deep(table) {
  display: block;
  width: 100%;
  overflow-x: auto;
  margin: 1.25rem 0;
  border-collapse: collapse;
  font-size: 0.9375rem;
}

.portal-prose :deep(th),
.portal-prose :deep(td) {
  border: 1px solid var(--border);
  padding: 0.5rem 0.75rem;
  text-align: left;
  vertical-align: top;
}

.portal-prose :deep(th) {
  background-color: var(--muted);
  font-weight: 600;
}
</style>
