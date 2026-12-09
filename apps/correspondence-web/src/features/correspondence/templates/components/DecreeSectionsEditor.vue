<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  DECREE_STRING_SECTIONS,
  getDecreeStringList,
  useDecreeSectionsModel,
} from '../composables/useDecreeSectionsModel'
import type { PlaceholderItem } from '../config/placeholders'
import type { DecreeSections } from '../types'
import DecreeDecisionsSection from './DecreeDecisionsSection.vue'
import DecreeStringListSection from './DecreeStringListSection.vue'

const props = withDefaults(
  defineProps<{
    placeholders?: readonly PlaceholderItem[]
    disabled?: boolean
  }>(),
  {
    disabled: false,
  },
)

const model = defineModel<DecreeSections>({ required: true })

const {
  focusTarget,
  updateHeaderTitle,
  updateAboutTitle,
  addStringItem,
  updateStringItem,
  removeStringItem,
  moveStringItem,
  addDecision,
  updateDecisionField,
  removeDecision,
  moveDecision,
  insertToken,
} = useDecreeSectionsModel(model, () => props.disabled)
</script>

<template>
  <div class="space-y-4 rounded-md border p-3">
    <div
      v-if="placeholders?.length"
      class="flex flex-wrap items-center gap-1.5 rounded-md border bg-muted/20 p-2"
    >
      <span class="text-control text-muted-foreground">Sisipkan Variabel:</span>
      <Button
        v-for="item in placeholders"
        :key="item.token"
        type="button"
        variant="outline"
        size="xs"
        :disabled="disabled"
        :data-testid="`placeholder-chip-${item.token}`"
        @click="insertToken(item.token)"
      >
        <span>{{ item.label }}</span>
        <span class="text-muted-foreground">{{ item.token }}</span>
      </Button>
    </div>

    <div class="space-y-3">
      <FloatingLabelField
        label="Judul Surat Keputusan"
        required
        :floating="Boolean(model.headerTitle)"
      >
        <Input
          :model-value="model.headerTitle"
          :disabled="disabled"
          @focus="focusTarget = { kind: 'headerTitle' }"
          @update:model-value="updateHeaderTitle"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Tentang"
        required
        floating
      >
        <Textarea
          :model-value="model.aboutTitle"
          rows="2"
          :disabled="disabled"
          @focus="focusTarget = { kind: 'aboutTitle' }"
          @update:model-value="updateAboutTitle"
        />
      </FloatingLabelField>
    </div>

    <DecreeStringListSection
      v-for="section in DECREE_STRING_SECTIONS"
      :key="section.key"
      :section-key="section.key"
      :title="section.title"
      :add-label="section.addLabel"
      :item-label="section.itemLabel"
      :empty-text="section.emptyText"
      :items="getDecreeStringList(model, section.key)"
      :disabled="disabled"
      @add="addStringItem(section.key)"
      @update="(index, value) => updateStringItem(section.key, index, value)"
      @remove="(index) => removeStringItem(section.key, index)"
      @move="
        (index, direction) => moveStringItem(section.key, index, direction)
      "
      @focus-item="
        (index) => (focusTarget = { kind: 'list', key: section.key, index })
      "
    />

    <DecreeDecisionsSection
      :decisions="model.decisions"
      :disabled="disabled"
      @add="addDecision"
      @update="updateDecisionField"
      @remove="removeDecision"
      @move="moveDecision"
      @focus-content="
        (index) => (focusTarget = { kind: 'decisionContent', index })
      "
    />

    <DecreeStringListSection
      section-key="copies"
      title="Tembusan"
      add-label="Tambah Tembusan"
      item-label="Tembusan"
      empty-text="Belum ada tembusan."
      :items="getDecreeStringList(model, 'copies')"
      :multiline="false"
      :disabled="disabled"
      @add="addStringItem('copies')"
      @update="(index, value) => updateStringItem('copies', index, value)"
      @remove="(index) => removeStringItem('copies', index)"
      @move="(index, direction) => moveStringItem('copies', index, direction)"
      @focus-item="
        (index) => (focusTarget = { kind: 'list', key: 'copies', index })
      "
    />
  </div>
</template>
