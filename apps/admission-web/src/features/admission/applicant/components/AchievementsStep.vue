<script setup lang="ts">
import type { TableColumn } from '@mts241alikhlash/ui'
import { Plus } from '@lucide/vue'
import { ActionCell, confirmedDelete, DataTable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { computed, h, watch } from 'vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { useAchievementsEditor } from '../composables/useAchievementsEditor'
import { achievementsSchemaFor } from '../schemas/achievementsAndPaymentSchemas'
import type { AchievementForm, ScholarshipForm } from '../types'
import AchievementEditorDialog from './AchievementEditorDialog.vue'
import ScholarshipEditorDialog from './ScholarshipEditorDialog.vue'

const props = defineProps<{
  editable: boolean
  uploadAttachment: (file: File) => Promise<{ id: string }>
}>()

const achievements = defineModel<AchievementForm[]>('achievements', {
  required: true,
})
const scholarships = defineModel<ScholarshipForm[]>('scholarships', {
  required: true,
})
const formOptions = useFormOptions()

const { values, validate, setValues } = useForm({
  validationSchema: toTypedSchema(
    achievementsSchemaFor(
      () => formOptions.data.value?.scholarshipCategories ?? [],
    ),
  ),
  initialValues: {
    achievements: achievements.value,
    scholarships: scholarships.value,
  },
})

watch([achievements, scholarships], ([nextAch, nextSch]) =>
  setValues({ achievements: nextAch, scholarships: nextSch }, false),
)

const editor = useAchievementsEditor({
  values,
  achievements,
  scholarships,
  setValues,
  validate,
  uploadAttachment: props.uploadAttachment,
})

const achColumns = computed<TableColumn<AchievementForm>[]>(() => [
  { accessorKey: 'year', header: 'Tahun' },
  { accessorKey: 'competitionName', header: 'Nama Lomba' },
  { accessorKey: 'rank', header: 'Peringkat' },
  {
    id: 'actions',
    header: 'Aksi',
    cell: ({ row }) =>
      h(ActionCell, {
        hideEdit: !props.editable,
        hideDelete: !props.editable,
        onEdit: () => editor.openEdit('achievements', row.index),
        onDelete: confirmedDelete(() =>
          Promise.resolve(editor.removeRow('achievements', row.index)),
        ),
      }),
  },
])

const schColumns = computed<TableColumn<ScholarshipForm>[]>(() => [
  { accessorKey: 'year', header: 'Tahun' },
  { accessorKey: 'scholarshipName', header: 'Nama Beasiswa' },
  { accessorKey: 'providerName', header: 'Instansi' },
  {
    id: 'actions',
    header: 'Aksi',
    cell: ({ row }) =>
      h(ActionCell, {
        hideEdit: !props.editable,
        hideDelete: !props.editable,
        onEdit: () => editor.openEdit('scholarships', row.index),
        onDelete: confirmedDelete(() =>
          Promise.resolve(editor.removeRow('scholarships', row.index)),
        ),
      }),
  },
])

defineExpose({ validate })
</script>

<template>
  <div class="space-y-4">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader
        standard
        class="flex flex-row items-center justify-between gap-2"
      >
        <CardTitle size="md">Prestasi (Opsional)</CardTitle>
        <Button
          v-if="editable"
          type="button"
          variant="outline"
          size="sm"
          @click="editor.openNew('achievements')"
        >
          <Plus class="size-4" />
          Tambah Prestasi
        </Button>
      </CardHeader>
      <CardContent variant="standard">
        <DataTable
          :columns="achColumns"
          :data="values.achievements ?? []"
          hide-pagination
          mobile="cards"
          item-label="prestasi"
        />
      </CardContent>
    </Card>

    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader
        standard
        class="flex flex-row items-center justify-between gap-2"
      >
        <CardTitle size="md">Beasiswa / Bantuan (Opsional)</CardTitle>
        <Button
          v-if="editable"
          type="button"
          variant="outline"
          size="sm"
          @click="editor.openNew('scholarships')"
        >
          <Plus class="size-4" />
          Tambah Beasiswa
        </Button>
      </CardHeader>
      <CardContent variant="standard">
        <DataTable
          :columns="schColumns"
          :data="values.scholarships ?? []"
          hide-pagination
          mobile="cards"
          item-label="beasiswa"
        />
      </CardContent>
    </Card>

    <AchievementEditorDialog
      v-if="editor.editing.value?.kind === 'achievements'"
      :open="true"
      :index="editor.editing.value.index"
      :file-name="
        editor.pendingFile.value?.name ||
        values.achievements?.[editor.editing.value.index]?.fileName ||
        ''
      "
      :editable="editable"
      :uploading="editor.uploading.value"
      @close="editor.closeEditor"
      @save="editor.saveEditor"
      @attach="editor.onAttach"
      @clear-attachment="editor.clearAttachment"
    />

    <ScholarshipEditorDialog
      v-if="editor.editing.value?.kind === 'scholarships'"
      :open="true"
      :index="editor.editing.value.index"
      :category-id="
        values.scholarships?.[editor.editing.value.index]?.categoryId ?? ''
      "
      :file-name="
        editor.pendingFile.value?.name ||
        values.scholarships?.[editor.editing.value.index]?.fileName ||
        ''
      "
      :editable="editable"
      :uploading="editor.uploading.value"
      @close="editor.closeEditor"
      @save="editor.saveEditor"
      @attach="editor.onAttach"
      @clear-attachment="editor.clearAttachment"
    />
  </div>
</template>
