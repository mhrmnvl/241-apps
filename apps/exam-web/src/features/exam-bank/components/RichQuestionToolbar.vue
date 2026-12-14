<script setup lang="ts">
import type { Editor } from '@tiptap/core'
import { ref, type Component } from 'vue'
import {
  Bold,
  ImagePlus,
  Italic,
  List,
  ListOrdered,
  Sigma,
  Subscript,
  Superscript,
  Underline,
} from '@lucide/vue'
import { TooltipButton } from '@mts241alikhlash/ui'

const props = defineProps<{
  editor: Editor
  compact: boolean
  allowImages: boolean
  uploading: boolean
}>()

const emit = defineEmits<{
  openMath: []
  fileSelected: [file: File]
}>()

const fileInput = ref<HTMLInputElement | null>(null)

interface FormatAction {
  mark: string
  label: string
  icon: Component
  run: () => void
}

const formatActions: FormatAction[] = [
  {
    mark: 'bold',
    label: 'Tebal',
    icon: Bold,
    run: () => props.editor.chain().focus().toggleBold().run(),
  },
  {
    mark: 'italic',
    label: 'Miring',
    icon: Italic,
    run: () => props.editor.chain().focus().toggleItalic().run(),
  },
  {
    mark: 'underline',
    label: 'Garis bawah',
    icon: Underline,
    run: () => props.editor.chain().focus().toggleUnderline().run(),
  },
  {
    mark: 'superscript',
    label: 'Pangkat (superskrip)',
    icon: Superscript,
    run: () => props.editor.chain().focus().toggleSuperscript().run(),
  },
  {
    mark: 'subscript',
    label: 'Indeks (subskrip)',
    icon: Subscript,
    run: () => props.editor.chain().focus().toggleSubscript().run(),
  },
  {
    mark: 'bulletList',
    label: 'Daftar poin',
    icon: List,
    run: () => props.editor.chain().focus().toggleBulletList().run(),
  },
  {
    mark: 'orderedList',
    label: 'Daftar bernomor',
    icon: ListOrdered,
    run: () => props.editor.chain().focus().toggleOrderedList().run(),
  },
]

function onFileChosen(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (file) emit('fileSelected', file)
}
</script>

<template>
  <div
    class="flex-wrap items-center gap-1 border-b bg-muted/30 p-1"
    :class="compact ? 'hidden group-focus-within:flex' : 'flex'"
  >
    <TooltipButton
      v-for="action in formatActions"
      :key="action.mark"
      :label="action.label"
      type="button"
      variant="ghost"
      size="icon"
      :class="{ 'bg-accent': editor.isActive(action.mark) }"
      @click="action.run"
    >
      <component :is="action.icon" />
    </TooltipButton>
    <TooltipButton
      label="Sisipkan rumus"
      type="button"
      variant="ghost"
      size="icon"
      @click="emit('openMath')"
    >
      <Sigma />
    </TooltipButton>
    <TooltipButton
      v-if="allowImages"
      label="Sisipkan gambar"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="uploading"
      @click="fileInput?.click()"
    >
      <ImagePlus />
    </TooltipButton>
    <input
      ref="fileInput"
      type="file"
      class="sr-only"
      accept="image/jpeg,image/png,image/webp"
      tabindex="-1"
      aria-hidden="true"
      @change="onFileChosen"
    />
  </div>
</template>
