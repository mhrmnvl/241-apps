<script setup lang="ts">
import type { Editor } from '@tiptap/vue-3'
import {
  Bold,
  Heading2,
  Heading3,
  ImagePlus,
  Italic,
  Link2,
  List,
  ListOrdered,
  Quote,
  Redo2,
  Undo2,
} from '@lucide/vue'
import { TooltipButton } from '@mts241alikhlash/ui'
import { Separator } from '@mts241alikhlash/ui/separator'

const props = defineProps<{
  editor: Editor
  disabled?: boolean
}>()

const emit = defineEmits<{
  openLibrary: []
  promptLink: []
}>()
</script>

<template>
  <div class="flex flex-wrap items-center gap-1 border-b bg-muted/40 p-1">
    <TooltipButton
      label="Tebal"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('bold') }"
      @click="props.editor.chain().focus().toggleBold().run()"
    >
      <Bold class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Miring"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('italic') }"
      @click="props.editor.chain().focus().toggleItalic().run()"
    >
      <Italic class="size-4" />
    </TooltipButton>

    <Separator
      orientation="vertical"
      class="mx-1 h-6"
    />

    <TooltipButton
      label="Judul bagian"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('heading', { level: 2 }) }"
      @click="props.editor.chain().focus().toggleHeading({ level: 2 }).run()"
    >
      <Heading2 class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Sub-judul"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('heading', { level: 3 }) }"
      @click="props.editor.chain().focus().toggleHeading({ level: 3 }).run()"
    >
      <Heading3 class="size-4" />
    </TooltipButton>

    <Separator
      orientation="vertical"
      class="mx-1 h-6"
    />

    <TooltipButton
      label="Daftar butir"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('bulletList') }"
      @click="props.editor.chain().focus().toggleBulletList().run()"
    >
      <List class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Daftar bernomor"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('orderedList') }"
      @click="props.editor.chain().focus().toggleOrderedList().run()"
    >
      <ListOrdered class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Kutipan"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('blockquote') }"
      @click="props.editor.chain().focus().toggleBlockquote().run()"
    >
      <Quote class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Tautan"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      :class="{ 'bg-accent': props.editor.isActive('link') }"
      @click="emit('promptLink')"
    >
      <Link2 class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Sisipkan gambar"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled"
      @click="emit('openLibrary')"
    >
      <ImagePlus class="size-4" />
    </TooltipButton>

    <Separator
      orientation="vertical"
      class="mx-1 h-6"
    />

    <TooltipButton
      label="Urungkan"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled || !props.editor.can().undo()"
      @click="props.editor.chain().focus().undo().run()"
    >
      <Undo2 class="size-4" />
    </TooltipButton>
    <TooltipButton
      label="Ulangi"
      type="button"
      variant="ghost"
      size="icon"
      :disabled="disabled || !props.editor.can().redo()"
      @click="props.editor.chain().focus().redo().run()"
    >
      <Redo2 class="size-4" />
    </TooltipButton>

    <slot name="toolbar-extra" />
  </div>
</template>
