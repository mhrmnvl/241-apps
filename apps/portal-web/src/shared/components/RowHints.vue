<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue'

const { tag = 'span' } = defineProps<{ tag?: string }>()

const EDGE = 2
const STEP = 0.7

const hint = useTemplateRef<HTMLElement>('hint')
const hasBefore = ref(false)
const hasAfter = ref(false)
let sizes: ResizeObserver | undefined
let items: MutationObserver | undefined

function look() {
  const row = hint.value?.parentElement
  if (!row) return
  const isSliding = getComputedStyle(row).overflowX !== 'visible'
  const left = row.scrollWidth - row.clientWidth - row.scrollLeft
  hasBefore.value = isSliding && row.scrollLeft > EDGE
  hasAfter.value = isSliding && left > EDGE
}

function follow() {
  const row = hint.value?.parentElement
  if (!row) return
  sizes?.disconnect()
  for (const element of [row, ...row.children]) sizes?.observe(element)
}

function slide(direction: 1 | -1) {
  const row = hint.value?.parentElement
  row?.scrollBy({ left: direction * row.clientWidth * STEP })
}

function showFocused({ target }: FocusEvent) {
  if (target instanceof Element) {
    target.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }
}

onMounted(() => {
  const row = hint.value?.parentElement
  if (!row) return
  row.addEventListener('scroll', look, { passive: true })
  row.addEventListener('focusin', showFocused)
  sizes = new ResizeObserver(look)
  items = new MutationObserver(follow)
  items.observe(row, { childList: true })
  follow()
})
onBeforeUnmount(() => {
  const row = hint.value?.parentElement
  row?.removeEventListener('scroll', look)
  row?.removeEventListener('focusin', showFocused)
  sizes?.disconnect()
  items?.disconnect()
})
</script>

<template>
  <component
    :is="tag"
    v-show="hasBefore"
    ref="hint"
    class="row-hint row-hint--before"
    aria-hidden="true"
    @click.stop="slide(-1)"
  />
  <component
    :is="tag"
    v-show="hasAfter"
    class="row-hint"
    aria-hidden="true"
    @click.stop="slide(1)"
  />
</template>
