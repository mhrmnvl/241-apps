<script setup lang="ts">
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import CorrespondencePageCard from '@/shared/components/CorrespondencePageCard.vue'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import CategoryManagerTab from '../components/CategoryManagerTab.vue'
import SequenceOffsetDialog from '../components/SequenceOffsetDialog.vue'
import TemplateEditorDialog from '../components/TemplateEditorDialog.vue'
import TemplateListTab from '../components/TemplateListTab.vue'
import { useTemplateDialogs } from '../composables/useTemplateDialogs'
import { useTemplates } from '../composables/useTemplates'

const {
  canManage,
  selectedYear,
  yearOptions,
  setYear,
  categories,
  categoriesPending,
  categoriesError,
  refetchCategories,
  templates,
  templatesPending,
  templatesError,
  refetchTemplates,
  createCategoryMutation,
  updateCategoryMutation,
  deleteCategoryMutation,
  setCategorySequenceMutation,
  createTemplateMutation,
  updateTemplateMutation,
  deleteTemplateMutation,
  duplicateTemplateMutation,
} = useTemplates()

const activeTab = useQueryState(
  'tab',
  queryEnum(['categories', 'templates'] as const, 'categories'),
)

const {
  categoryDialogOpen,
  editingCategory,
  categoryError,
  sequenceDialogOpen,
  sequenceCategory,
  sequenceError,
  templateDialogOpen,
  editingTemplate,
  templateError,
  openCreateCategory,
  openEditCategory,
  openSequenceDialog,
  handleCreateCategory,
  handleUpdateCategory,
  handleSetSequence,
  openCreateTemplate,
  openEditTemplate,
  handleCreateTemplate,
  handleUpdateTemplate,
  handleDuplicateTemplate,
} = useTemplateDialogs({
  createCategory: async (payload) => {
    await createCategoryMutation.mutateAsync(payload)
  },
  updateCategory: async (input) => {
    await updateCategoryMutation.mutateAsync(input)
  },
  setCategorySequence: async (input) => {
    await setCategorySequenceMutation.mutateAsync(input)
  },
  createTemplate: async (payload) => {
    await createTemplateMutation.mutateAsync(payload)
  },
  updateTemplate: async (input) => {
    await updateTemplateMutation.mutateAsync(input)
  },
  duplicateTemplate: (id) => {
    duplicateTemplateMutation.mutate(id)
  },
})
</script>

<template>
  <CorrespondencePageCard title="Kategori & Template">
    <Tabs v-model="activeTab">
      <TabsList>
        <TabsTrigger
          value="categories"
          data-testid="tab-categories"
        >
          Kategori &amp; Penomoran
        </TabsTrigger>
        <TabsTrigger
          value="templates"
          data-testid="tab-templates"
        >
          Template Surat
        </TabsTrigger>
      </TabsList>

      <TabsContent
        value="categories"
        class="pt-4"
      >
        <CategoryManagerTab
          :categories="categories"
          :selected-year="selectedYear"
          :year-options="yearOptions"
          :is-loading="categoriesPending"
          :is-error="categoriesError"
          :can-manage="canManage"
          :delete-category="(cat) => deleteCategoryMutation.mutateAsync(cat.id)"
          @update:year="setYear"
          @add="openCreateCategory"
          @edit="openEditCategory"
          @sequence="openSequenceDialog"
          @retry="() => void refetchCategories()"
        />
      </TabsContent>

      <TabsContent
        value="templates"
        class="pt-4"
      >
        <TemplateListTab
          :templates="templates"
          :categories="categories"
          :is-loading="templatesPending"
          :is-error="templatesError"
          :can-manage="canManage"
          :delete-template="(tpl) => deleteTemplateMutation.mutateAsync(tpl.id)"
          @add="openCreateTemplate"
          @edit="openEditTemplate"
          @duplicate="handleDuplicateTemplate"
          @retry="() => void refetchTemplates()"
        />
      </TabsContent>
    </Tabs>

    <template #dialogs>
      <CategoryFormDialog
        v-model:open="categoryDialogOpen"
        :editing="editingCategory"
        :submitting="
          createCategoryMutation.isPending.value ||
          updateCategoryMutation.isPending.value
        "
        :error-message="categoryError"
        @create="handleCreateCategory"
        @update="handleUpdateCategory"
      />

      <SequenceOffsetDialog
        v-model:open="sequenceDialogOpen"
        :category="sequenceCategory"
        :initial-year="selectedYear"
        :submitting="setCategorySequenceMutation.isPending.value"
        :error-message="sequenceError"
        @submit="handleSetSequence"
      />

      <TemplateEditorDialog
        v-model:open="templateDialogOpen"
        :categories="categories"
        :editing="editingTemplate"
        :submitting="
          createTemplateMutation.isPending.value ||
          updateTemplateMutation.isPending.value
        "
        :error-message="templateError"
        @create="handleCreateTemplate"
        @update="handleUpdateTemplate"
      />
    </template>
  </CorrespondencePageCard>
</template>
