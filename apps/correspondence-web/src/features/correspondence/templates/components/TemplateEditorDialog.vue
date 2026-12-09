<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { useForm } from '@mts241alikhlash/ui/form'
import { Label } from '@mts241alikhlash/ui/label'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { placeholdersForEntitySource } from '../config/placeholders'
import {
  type TemplateEditorRichContent,
  buildTemplatePayload,
  createTemplateFormValues,
  createTemplateRichContent,
} from '../schemas/templatePayload'
import { templateFormSchema } from '../schemas/templatesSchemas'
import type {
  CreateTemplatePayload,
  LetterCategoryWithSequence,
  LetterTemplate,
  UpdateTemplatePayload,
} from '../types'
import DecreeSectionsEditor from './DecreeSectionsEditor.vue'
import RichTextEditor from './RichTextEditor.vue'
import TemplateAppendixSection from './TemplateAppendixSection.vue'
import TemplateBasicFields from './TemplateBasicFields.vue'
import TemplateToggleGrid from './TemplateToggleGrid.vue'

const props = defineProps<{
  open: boolean
  categories: LetterCategoryWithSequence[]
  editing: LetterTemplate | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateTemplatePayload]
  update: [payload: { id: string; data: UpdateTemplatePayload }]
}>()

const content = ref<TemplateEditorRichContent>(createTemplateRichContent(null))
const sectionError = ref<string | null>(null)

const categoryOptions = computed(() =>
  props.categories.filter(
    (cat) => cat.isActive || cat.id === props.editing?.categoryId,
  ),
)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: templateFormSchema,
  initialValues: createTemplateFormValues(null),
})

const activePlaceholders = computed(() =>
  placeholdersForEntitySource(values.entitySource),
)
const combinedError = computed(() => sectionError.value ?? props.errorMessage)

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    sectionError.value = null
    resetForm({
      values: createTemplateFormValues(editing, categoryOptions.value[0]),
    })
    content.value = createTemplateRichContent(editing)
  },
  { immediate: true },
)

function handleCategoryChange(value: AcceptableValue): void {
  if (typeof value !== 'string') return
  setFieldValue('categoryId', value)
  if (!props.editing) {
    const selected = props.categories.find((cat) => cat.id === value)
    if (selected) {
      setFieldValue('layoutType', selected.defaultLayout)
    }
  }
}

const onSubmit = handleSubmit((form) => {
  sectionError.value = null
  const result = buildTemplatePayload(form, content.value)
  if (!result.ok) {
    sectionError.value = result.error
    return
  }
  if (props.editing) {
    emit('update', { id: props.editing.id, data: result.payload })
    return
  }
  emit('create', result.payload)
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="template-editor-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Template Surat' : 'Tambah Template Surat' }}
        </DialogTitle>
        <DialogDescription>
          Atur kategori, tata letak, placeholder entitas, redaksi isi surat,
          serta lampiran opsional template.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="combinedError"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ combinedError }}</AlertDescription>
          </Alert>

          <TemplateBasicFields
            :categories="categoryOptions"
            :disabled="submitting"
            @category-change="handleCategoryChange"
          />

          <TemplateToggleGrid
            :values="values"
            :disabled="submitting"
            @toggle="(field, value) => setFieldValue(field, value)"
          />

          <div
            v-if="
              values.layoutType === 'FORMAL_LETTER' && values.showRecipientBlock
            "
            class="space-y-2"
          >
            <Label>Blok Tujuan Default (Opsional)</Label>
            <RichTextEditor
              v-model="content.defaultRecipientHtml"
              label="Blok Tujuan Default"
              min-height-class="min-h-20"
              :placeholders="activePlaceholders"
              :disabled="submitting"
            />
          </div>

          <div
            v-if="values.layoutType === 'FORMAL_LETTER'"
            class="space-y-2"
          >
            <Label>Isi Template Surat</Label>
            <RichTextEditor
              v-model="content.bodyHtml"
              label="Isi Template Surat"
              :placeholders="activePlaceholders"
              :disabled="submitting"
            />
          </div>

          <div
            v-else
            class="space-y-2"
          >
            <Label>Struktur Surat Keputusan (SK)</Label>
            <DecreeSectionsEditor
              v-model="content.decreeSections"
              :placeholders="activePlaceholders"
              :disabled="submitting"
            />
          </div>

          <TemplateAppendixSection
            v-if="values.hasAppendix"
            v-model:appendix-html="content.appendixHtml"
            :placeholders="activePlaceholders"
            :disabled="submitting"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
