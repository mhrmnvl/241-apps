<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import { EditorContent, useEditor } from '@tiptap/vue-3'
import { toast } from 'vue-sonner'
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { examBankApi } from '../api/examBankApi'
import MathDialog from './MathDialog.vue'
import RichQuestionToolbar from './RichQuestionToolbar.vue'
import { buildExtensions } from './tiptap/extensions'
import type { MathEdit } from './tiptap/mathInline'

const MAX_IMAGE_BYTES = 2 * 1024 * 1024
const IMAGE_TYPES = ['image/jpeg', 'image/png', 'image/webp']

const props = withDefaults(
  defineProps<{
    label: string
    compact?: boolean
    singleLine?: boolean
    allowImages?: boolean
  }>(),
  { compact: false, singleLine: false, allowImages: true },
)
const model = defineModel<string>({ required: true })

const mathOpen = ref(false)
const mathInitial = ref('')
const editingAt = ref<number | null>(null)
const uploading = ref(false)

function openMath(edit?: MathEdit) {
  mathInitial.value = edit?.latex ?? ''
  editingAt.value = edit?.pos ?? null
  mathOpen.value = true
}

const editor = useEditor({
  content: model.value,
  extensions: buildExtensions(openMath),
  editorProps: {
    attributes: {
      class: `${props.compact ? 'min-h-8 py-[1px]' : 'min-h-28 py-2'} px-2 text-control focus:outline-none [&_ol]:list-decimal [&_ol]:pl-5 [&_p]:my-1 [&_ul]:list-disc [&_ul]:pl-5`,
      'aria-label': props.label,
      dir: 'auto',
    },
    handleKeyDown: (_view, event) => {
      if (props.singleLine && event.key === 'Enter') return true
      return false
    },
  },
  onUpdate: ({ editor: instance }) => {
    model.value = instance.getHTML()
  },
})

watch(model, (value) => {
  if (editor.value && value !== editor.value.getHTML()) {
    editor.value.commands.setContent(value, { emitUpdate: false })
  }
})

onBeforeUnmount(() => editor.value?.destroy())

function insertMath(latex: string) {
  const chain = editor.value?.chain().focus()
  if (!chain) return
  if (editingAt.value !== null) {
    chain
      .setNodeSelection(editingAt.value)
      .updateAttributes('mathInline', { latex })
      .run()
  } else {
    chain.insertContent({ type: 'mathInline', attrs: { latex } }).run()
  }
  editingAt.value = null
}

async function uploadImage(picked: File) {
  if (!IMAGE_TYPES.includes(picked.type)) {
    toast.error('Gambar harus JPG, PNG, atau WebP.')
    return
  }
  const file = await compressImage(picked)
  if (!file) return
  if (file.size > MAX_IMAGE_BYTES) {
    toast.error('Ukuran gambar maksimal 2 MB.')
    return
  }
  uploading.value = true
  try {
    const response = await examBankApi.uploadImage(file)
    const id = response?.id
    if (id) {
      editor.value
        ?.chain()
        .focus()
        .insertContent({ type: 'examImage', attrs: { fileId: id } })
        .run()
    }
  } catch (err: unknown) {
    notifyError(err, 'Gagal mengunggah gambar.')
  } finally {
    uploading.value = false
  }
}

defineExpose({ insertMath, uploadImage, openMath })
</script>

<template>
  <div class="group rounded-md border">
    <RichQuestionToolbar
      v-if="editor"
      :editor="editor"
      :compact="compact"
      :allow-images="allowImages"
      :uploading="uploading"
      @open-math="openMath()"
      @file-selected="uploadImage"
    />
    <EditorContent :editor="editor" />
    <MathDialog
      v-model:open="mathOpen"
      :initial="mathInitial"
      :editing="editingAt !== null"
      @confirm="insertMath"
    />
  </div>
</template>
