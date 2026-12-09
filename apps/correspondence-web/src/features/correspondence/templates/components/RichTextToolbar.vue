<script setup lang="ts">
import { computed } from 'vue'
import type { Editor } from '@tiptap/core'
import {
  Bold,
  Italic,
  List,
  ListOrdered,
  Table2,
  Trash2,
  Underline,
} from '@lucide/vue'
import { TooltipButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'

const props = withDefaults(
  defineProps<{
    editor: Editor
    disabled?: boolean
  }>(),
  {
    disabled: false,
  },
)

const formatActions = computed(() => [
  {
    key: 'bold',
    label: 'Tebal',
    icon: Bold,
    active: props.editor.isActive('bold'),
    run: () => props.editor.chain().focus().toggleBold().run(),
  },
  {
    key: 'italic',
    label: 'Miring',
    icon: Italic,
    active: props.editor.isActive('italic'),
    run: () => props.editor.chain().focus().toggleItalic().run(),
  },
  {
    key: 'underline',
    label: 'Garis bawah',
    icon: Underline,
    active: props.editor.isActive('underline'),
    run: () => props.editor.chain().focus().toggleUnderline().run(),
  },
  {
    key: 'bulletList',
    label: 'Daftar poin',
    icon: List,
    active: props.editor.isActive('bulletList'),
    run: () => props.editor.chain().focus().toggleBulletList().run(),
  },
  {
    key: 'orderedList',
    label: 'Daftar bernomor',
    icon: ListOrdered,
    active: props.editor.isActive('orderedList'),
    run: () => props.editor.chain().focus().toggleOrderedList().run(),
  },
])

function insertTable(): void {
  if (props.disabled) return
  props.editor
    .chain()
    .focus()
    .insertTable({ rows: 3, cols: 3, withHeaderRow: true })
    .run()
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-1 border-b bg-muted/30 p-1">
    <TooltipButton
      v-for="action in formatActions"
      :key="action.key"
      :label="action.label"
      :disabled="disabled"
      :class="{ 'bg-accent': action.active }"
      @click="action.run()"
    >
      <component :is="action.icon" />
    </TooltipButton>

    <TooltipButton
      label="Sisipkan tabel"
      :disabled="disabled"
      :class="{ 'bg-accent': editor.isActive('table') }"
      @click="insertTable"
    >
      <Table2 />
    </TooltipButton>

    <template v-if="editor.isActive('table')">
      <Button
        type="button"
        variant="ghost"
        size="xs"
        :disabled="disabled"
        @click="editor.chain().focus().addRowAfter().run()"
      >
        + Baris
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="xs"
        :disabled="disabled"
        @click="editor.chain().focus().deleteRow().run()"
      >
        - Baris
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="xs"
        :disabled="disabled"
        @click="editor.chain().focus().addColumnAfter().run()"
      >
        + Kolom
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="xs"
        :disabled="disabled"
        @click="editor.chain().focus().deleteColumn().run()"
      >
        - Kolom
      </Button>
      <TooltipButton
        label="Hapus tabel"
        :disabled="disabled"
        @click="editor.chain().focus().deleteTable().run()"
      >
        <Trash2 />
      </TooltipButton>
    </template>
  </div>
</template>
