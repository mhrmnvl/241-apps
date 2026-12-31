<script setup lang="ts">
import { ArrowUp, ChevronDown, Menu } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import { computed, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import { useCurrentPart } from '../composables/useCurrentPart'
import { sectionHref } from '../data/landingSections'

const emit = defineEmits<{ menu: [] }>()

const { currentId, isPastHeader, pageName, parts, update } = useCurrentPart()
const isListOpen = ref(false)
const nextFocus = ref('')
const currentLabel = computed(
  () => parts.value.find(({ id }) => id === currentId.value)?.label ?? '',
)

watch(isPastHeader, (isPast) => {
  if (!isPast) isListOpen.value = false
})

watch(isListOpen, (isOpen) => {
  if (isOpen) update()
})

function moveSideways(event: KeyboardEvent, key: string) {
  event.preventDefault()
  event.target?.dispatchEvent(
    new KeyboardEvent('keydown', { key, bubbles: true }),
  )
}

function goToTop() {
  nextFocus.value = '.brand-link'
  window.scrollTo({ top: 0 })
}

function moveFocus(event: Event) {
  if (!nextFocus.value) return
  const target = document.querySelector<HTMLElement>(nextFocus.value)
  nextFocus.value = ''
  if (!target) return
  event.preventDefault()
  if (target.tabIndex < 0) target.tabIndex = -1
  target.focus({ preventScroll: true })
}
</script>

<template>
  <nav
    class="landing-pill"
    :class="{ 'landing-pill--shown': isPastHeader }"
    aria-label="Navigasi cepat"
  >
    <RouterLink
      to="/"
      class="pill-logo"
      aria-label="Beranda"
    >
      <img
        src="/logo.webp"
        alt=""
        width="26"
        height="28"
      />
    </RouterLink>

    <DropdownMenu
      v-if="parts.length > 0"
      v-model:open="isListOpen"
      :modal="false"
    >
      <DropdownMenuTrigger as-child>
        <Button
          type="button"
          class="pill-part marker-chip"
        >
          <span class="sr-only">Bagian halaman ini:</span>
          <span class="pill-name">{{ currentLabel }}</span>
          <ChevronDown aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent
        class="pill-list scattered"
        align="center"
        :side-offset="12"
        :collision-padding="8"
        @close-auto-focus="moveFocus"
        @keydown.left="moveSideways($event, 'ArrowUp')"
        @keydown.right="moveSideways($event, 'ArrowDown')"
      >
        <DropdownMenuItem
          v-for="{ id, label } in parts"
          :key="id"
          as-child
          @select="nextFocus = `#${id} h2`"
        >
          <RouterLink
            :to="sectionHref(id)"
            :aria-current="id === currentId ? 'location' : undefined"
          >
            {{ label }}
          </RouterLink>
        </DropdownMenuItem>
        <DropdownMenuItem @select="goToTop">
          <ArrowUp aria-hidden="true" />
          Kembali ke atas
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
    <span
      v-else
      class="pill-name pill-page"
      >{{ pageName }}</span
    >

    <Button
      type="button"
      variant="outline"
      size="icon"
      class="marker-icon"
      aria-label="Menu"
      aria-haspopup="dialog"
      @click="emit('menu')"
    >
      <Menu aria-hidden="true" />
    </Button>
  </nav>
</template>
