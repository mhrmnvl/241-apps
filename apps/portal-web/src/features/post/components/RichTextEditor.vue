<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import Link from '@tiptap/extension-link'
import StarterKit from '@tiptap/starter-kit'
import { EditorContent, useEditor } from '@tiptap/vue-3'
import {
  MediaLibraryDialog,
  useDraftMediaPreviews,
  type MediaSelection,
} from '@/features/media'
import { PortalImage } from '../extensions/portalImageExtension'
import RichTextLinkDialog from './RichTextLinkDialog.vue'
import RichTextToolbar from './RichTextToolbar.vue'

const model = defineModel<string>({ required: true })

const props = withDefaults(
  defineProps<{
    placeholder?: string
    disabled?: boolean
  }>(),
  {
    placeholder: '',
    disabled: false,
  },
)

const { previewMap, rememberPreview, resolveMediaPreview } =
  useDraftMediaPreviews()
const libraryOpen = ref(false)
const linkOpen = ref(false)
const linkHref = ref('')
const previewListeners = new Set<() => void>()

function subscribePreview(listener: () => void) {
  previewListeners.add(listener)
  return () => {
    previewListeners.delete(listener)
  }
}

const editor = useEditor({
  content: model.value,
  editable: !props.disabled,
  extensions: [
    StarterKit.configure({ heading: { levels: [2, 3, 4] }, link: false }),
    PortalImage.configure({
      inline: false,
      resolveDisplaySrc: (src: string) => resolveMediaPreview(src, src),
      subscribePreview,
    }),
    Link.configure({ openOnClick: false, autolink: true }),
  ],
  editorProps: {
    attributes: {
      class: 'prose prose-sm max-w-none min-h-64 px-4 py-3 focus:outline-none',
      ...(props.placeholder ? { 'data-placeholder': props.placeholder } : {}),
    },
  },
  onUpdate: ({ editor: instance }) => {
    model.value = instance.getHTML()
  },
})

watch(
  () => props.disabled,
  (isDisabled) => {
    editor.value?.setEditable(!isDisabled)
  },
)

watch(model, (value) => {
  if (editor.value && value !== editor.value.getHTML()) {
    editor.value.commands.setContent(value, { emitUpdate: false })
  }
})

watch(
  previewMap,
  () => {
    for (const listener of previewListeners) {
      listener()
    }
  },
  { deep: false },
)

onBeforeUnmount(() => {
  previewListeners.clear()
  editor.value?.destroy()
})

function openLinkDialog() {
  const href: unknown = editor.value?.getAttributes('link').href
  linkHref.value = typeof href === 'string' ? href : ''
  linkOpen.value = true
}

function saveLink(href: string) {
  const chain = editor.value?.chain().focus().extendMarkRange('link')
  if (href === '') chain?.unsetLink().run()
  else chain?.setLink({ href }).run()
}

function insertImage(src: string, alt: string) {
  editor.value?.chain().focus().setImage({ src, alt }).run()
}

function onSelectImage(selection: MediaSelection) {
  rememberPreview(selection.fileId, selection.previewUrl)
  insertImage(selection.publicUrl, selection.altText)
}

defineExpose({ insertImage })
</script>

<template>
  <div class="rounded-md border">
    <RichTextToolbar
      v-if="editor"
      :editor="editor"
      :disabled="disabled"
      @open-library="libraryOpen = true"
      @open-link="openLinkDialog"
    >
      <template #toolbar-extra>
        <slot name="toolbar-extra" />
      </template>
    </RichTextToolbar>

    <EditorContent :editor="editor" />

    <MediaLibraryDialog
      v-model:open="libraryOpen"
      @select="onSelectImage"
    />
    <RichTextLinkDialog
      v-model:open="linkOpen"
      :href="linkHref"
      @save="saveLink"
    />
  </div>
</template>
