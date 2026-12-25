<script setup lang="ts">
import { vDigits } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  FormControl,
  FormField,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { computed, ref, useId, watch } from 'vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import RegionSelect from '../../shared/components/RegionSelect.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { RegionCodes } from '../../shared/types'
import { normalizeParentForm } from '../domain/blankForms'
import { addressOwnerOf, isGone } from '../schemas/commonSchemas'
import { parentsSchemaFor } from '../schemas/parentsSchema'
import type { ParentForm } from '../types'

defineProps<{
  editable: boolean
}>()

const parents = defineModel<ParentForm[]>({ required: true })
const formOptions = useFormOptions()
const checkboxId = useId()

const lifeStatuses = computed(
  () => formOptions.data.value?.parentLifeStatuses ?? [],
)
const owner = computed(() => addressOwnerOf(parents.value, lifeStatuses.value))

const { values, errors, validate, setValues } = useForm({
  validationSchema: toTypedSchema(
    parentsSchemaFor(() => lifeStatuses.value, 'addresses'),
  ),
  initialValues: { parents: parents.value },
})

watch(parents, (next) => setValues({ parents: next }, false))
watch(
  values,
  (next) => {
    if (next.parents) {
      parents.value.splice(
        0,
        parents.value.length,
        ...next.parents.map((p) => normalizeParentForm(p)),
      )
    }
  },
  { deep: true },
)

function regionOf(index: number): RegionCodes {
  const parent = values.parents?.[index]
  return {
    provinceCode: parent?.provinceCode ?? '',
    regencyCode: parent?.regencyCode ?? '',
    districtCode: parent?.districtCode ?? '',
    villageCode: parent?.villageCode ?? '',
  }
}

const attempted = ref(false)

function isRegionInvalid(index: number): boolean {
  if (!attempted.value) return false
  const map = errors.value
  return Boolean(
    map[`parents[${index}].provinceCode`] ||
    map[`parents[${index}].regencyCode`] ||
    map[`parents[${index}].districtCode`] ||
    map[`parents[${index}].villageCode`],
  )
}

function setRegion(index: number, region: RegionCodes): void {
  setValues(
    {
      parents: (values.parents ?? []).map((parent, at) =>
        at === index ? { ...parent, ...region } : parent,
      ),
    },
    attempted.value,
  )
}

function validateAll() {
  attempted.value = true
  return validate()
}

defineExpose({ validate: validateAll })
</script>

<template>
  <div class="space-y-4">
    <template
      v-for="(parent, index) in parents"
      :key="parent.relation"
    >
      <Card
        v-if="
          parent.relation !== owner &&
          !isGone(lifeStatuses, parent.lifeStatusId)
        "
        gap="none"
        class="overflow-hidden"
      >
        <CardHeader standard>
          <CardTitle size="md">
            Alamat {{ PARENT_RELATION_LABELS[parent.relation] }}
          </CardTitle>
        </CardHeader>
        <CardContent
          variant="standard"
          class="grid gap-x-4 gap-y-1 sm:grid-cols-2"
        >
          <FormField
            v-slot="{ rawValue, handleChange }"
            :name="`parents[${index}].sameAddressAsStudent`"
          >
            <label
              :for="`${checkboxId}-${index}`"
              class="flex min-h-[var(--control-h-lg,2.25rem)] items-center gap-3 rounded-md border border-input bg-transparent px-3 py-2 text-control sm:col-span-2"
              :class="
                editable ? 'cursor-pointer hover:border-primary' : 'opacity-60'
              "
            >
              <Checkbox
                :id="`${checkboxId}-${index}`"
                :model-value="rawValue === true"
                :disabled="!editable"
                @update:model-value="handleChange($event === true)"
              />
              Alamat sama dengan alamat
              {{ (PARENT_RELATION_LABELS[owner] ?? 'ayah').toLowerCase() }}
            </label>
          </FormField>

          <template v-if="!values.parents?.[index]?.sameAddressAsStudent">
            <AdmissionField
              v-slot="{ componentField }"
              :name="`parents[${index}].street`"
              label="Alamat (Jalan)"
              required
              class="sm:col-span-2"
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  :disabled="!editable"
                />
              </FormControl>
            </AdmissionField>

            <div class="grid grid-cols-2 gap-x-4 gap-y-1">
              <AdmissionField
                v-slot="{ componentField }"
                :name="`parents[${index}].rt`"
                label="RT"
                required
              >
                <FormControl>
                  <Input
                    v-digits
                    v-bind="componentField"
                    inputmode="numeric"
                    maxlength="3"
                    :disabled="!editable"
                  />
                </FormControl>
              </AdmissionField>

              <AdmissionField
                v-slot="{ componentField }"
                :name="`parents[${index}].rw`"
                label="RW"
                required
              >
                <FormControl>
                  <Input
                    v-digits
                    v-bind="componentField"
                    inputmode="numeric"
                    maxlength="3"
                    :disabled="!editable"
                  />
                </FormControl>
              </AdmissionField>
            </div>

            <AdmissionField
              v-slot="{ componentField }"
              :name="`parents[${index}].postalCode`"
              label="Kode Pos"
              required
            >
              <FormControl>
                <Input
                  v-digits
                  v-bind="componentField"
                  inputmode="numeric"
                  maxlength="5"
                  :disabled="!editable"
                />
              </FormControl>
            </AdmissionField>

            <div class="sm:col-span-2">
              <RegionSelect
                :model-value="regionOf(index)"
                :disabled="!editable"
                :invalid="isRegionInvalid(index)"
                @update:model-value="setRegion(index, $event)"
              />
            </div>
          </template>
        </CardContent>
      </Card>
    </template>
  </div>
</template>
