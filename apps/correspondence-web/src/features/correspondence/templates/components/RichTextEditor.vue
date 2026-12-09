<script setup lang="ts">
import { onBeforeUnmount, watch } from 'vue'
import {
  Table,
  TableCell,
  TableHeader,
  TableRow,
} from '@tiptap/extension-table'
import StarterKit from '@tiptap/starter-kit'
import { EditorContent, useEditor } from '@tiptap/vue-3'
import { Button } from '@mts241alikhlash/ui/button'
import type { PlaceholderItem } from '../config/placeholders'
import RichTextToolbar from './RichTextToolbar.vue'

const props = withDefaults(
  defineProps<{
    label: string
    placeholders?: readonly PlaceholderItem[]
    disabled?: boolean
    minHeightClass?: string
  }>(),
  {
    disabled: false,
    minHeightClass: 'min-h-36',
  },
)

const model = defineModel<string>({ default: '' })

const editor = useEditor({
  content: model.value,
  editable: !props.disabled,
  extensions: [
    StarterKit.configure({
      heading: { levels: [2, 3] },
      codeBlock: false,
      code: false,
      horizontalRule: false,
      link: false,
    }),
    Table.configure({ resizable: false }),
    TableRow,
    TableHeader,
    TableCell,
  ],
  editorProps: {
    attributes: {
      class: `${props.minHeightClass} px-3 py-2 text-control focus:outline-none [&_h2]:font-semibold [&_h3]:font-semibold [&_ol]:list-decimal [&_ol]:pl-5 [&_p]:my-1 [&_ul]:list-disc [&_ul]:pl-5 [&_table]:my-2 [&_table]:w-full [&_table]:border-collapse [&_td]:border [&_td]:border-border [&_td]:p-1.5 [&_th]:border [&_th]:border-border [&_th]:bg-muted/30 [&_th]:p-1.5 [&_th]:text-left [&_th]:font-medium`,
      'aria-label': props.label,
      dir: 'auto',
    },
  },
  onUpdate: ({ editor: instance }) => {
    const nextHtml = instance.getHTML()
    if (nextHtml !== model.value) {
      model.value = nextHtml
    }
  },
})

watch(
  () => model.value,
  (value) => {
    const instance = editor.value
    if (!instance) return
    const current = instance.getHTML()
    if (value === current) return
    if (!value && instance.isEmpty) return
    instance.commands.setContent(value || '', { emitUpdate: false })
  },
)

watch(
  () => props.disabled,
  (disabled) => {
    editor.value?.setEditable(!disabled, false)
  },
)

onBeforeUnmount(() => {
  editor.value?.destroy()
})

function insertPlaceholder(token: string): void {
  if (props.disabled) return
  const instance = editor.value
  if (instance) {
    instance.chain().focus().insertContent(token).run()
    const nextHtml = instance.getHTML()
    if (nextHtml !== model.value) {
      model.value = nextHtml
    }
    return
  }
  model.value = `${model.value}${token}`
}

defineExpose({ insertPlaceholder })
</script>

<template>
  <div class="rounded-md border border-input bg-background">
    <RichTextToolbar
      v-if="editor"
      :editor="editor"
      :disabled="disabled"
    />

    <div
      v-if="placeholders?.length"
      class="flex flex-wrap items-center gap-1.5 border-b bg-muted/20 px-2 py-1.5"
    >
      <span class="text-control text-muted-foreground">Variabel:</span>
      <Button
        v-for="item in placeholders"
        :key="item.token"
        type="button"
        variant="outline"
        size="xs"
        :disabled="disabled"
        :data-testid="`placeholder-chip-${item.token}`"
        @click="insertPlaceholder(item.token)"
      >
        <span>{{ item.label }}</span>
        <span class="text-muted-foreground">{{ item.token }}</span>
      </Button>
    </div>

    <EditorContent :editor="editor" />
  </div>
</template>
