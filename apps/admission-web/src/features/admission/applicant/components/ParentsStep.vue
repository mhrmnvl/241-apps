<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import OptionSelect from '../../shared/components/OptionSelect.vue'
import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { useParentsForm } from '../composables/useParentsForm'
import type { ParentForm, ParentRelation } from '../types'
import ParentCardFields from './ParentCardFields.vue'

const props = defineProps<{
  editable: boolean
  guardianRelation: ParentRelation
  onChooseGuardian: (relation: ParentRelation) => void
}>()

const parents = defineModel<ParentForm[]>({ required: true })
const { validate } = useParentsForm(parents)

const GUARDIAN_CHOICES = [
  { id: 'FATHER', name: 'Sama dengan ayah' },
  { id: 'MOTHER', name: 'Sama dengan ibu' },
  { id: 'GUARDIAN', name: 'Orang lain' },
]

const fifteenYearsAgo = (() => {
  const date = new Date()
  date.setFullYear(date.getFullYear() - 15)
  return date.toISOString().slice(0, 10)
})()

function chooseGuardian(raw: string): void {
  if (raw === 'FATHER' || raw === 'MOTHER' || raw === 'GUARDIAN') {
    props.onChooseGuardian(raw)
  }
}

defineExpose({ validate })
</script>

<template>
  <div class="space-y-4">
    <Card
      v-for="(parent, index) in parents"
      :key="parent.relation"
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader
        standard
        class="flex-wrap"
      >
        <CardTitle
          size="md"
          class="flex flex-wrap items-center gap-2"
        >
          {{
            parent.relation === 'GUARDIAN'
              ? 'Wali siswa'
              : `${PARENT_RELATION_LABELS[parent.relation]} Kandung`
          }}
          <Badge
            v-if="parent.isPrimary && parent.relation === 'MOTHER'"
            variant="secondary"
          >
            Wali
          </Badge>
        </CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="grid gap-x-4 gap-y-1 sm:grid-cols-2"
      >
        <div
          v-if="parent.relation === 'GUARDIAN'"
          class="sm:col-span-2"
        >
          <FloatingLabelField
            label="Wali siswa"
            :floating="true"
            class="admission-field"
          >
            <OptionSelect
              label="Wali siswa"
              :model-value="guardianRelation"
              :options="GUARDIAN_CHOICES"
              :disabled="!editable"
              @update:model-value="chooseGuardian"
            />
          </FloatingLabelField>
        </div>

        <ParentCardFields
          :parent="parent"
          :index="index"
          :editable="editable"
          :max-birth-date="fifteenYearsAgo"
        />
      </CardContent>
    </Card>

    <Card
      v-if="!parents.some((parent) => parent.relation === 'GUARDIAN')"
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="md">Wali Siswa</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <FloatingLabelField
          label="Wali siswa"
          :floating="true"
          class="admission-field"
        >
          <OptionSelect
            label="Wali siswa"
            :model-value="guardianRelation"
            :options="GUARDIAN_CHOICES"
            :disabled="!editable"
            @update:model-value="chooseGuardian"
          />
        </FloatingLabelField>
      </CardContent>
    </Card>
  </div>
</template>
