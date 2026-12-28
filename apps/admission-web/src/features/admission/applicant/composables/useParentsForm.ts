import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { computed, watch } from 'vue'
import type { Ref } from 'vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { normalizeParentForm } from '../domain/blankForms'
import { parentsSchemaFor } from '../schemas/parentsSchema'
import type { ParentForm } from '../types'

export function useParentsForm(
  parents: Ref<ParentForm[]>,
  part?: Parameters<typeof parentsSchemaFor>[1],
) {
  const formOptions = useFormOptions()
  const lifeStatuses = computed(
    () => formOptions.data.value?.parentLifeStatuses ?? [],
  )
  const form = useForm({
    validationSchema: toTypedSchema(
      parentsSchemaFor(() => lifeStatuses.value, part),
    ),
    initialValues: { parents: parents.value },
  })

  watch(parents, (next) =>
    form.setValues({ parents: next.map((parent) => ({ ...parent })) }, false),
  )
  watch(
    form.values,
    (next) => {
      if (!next.parents) return
      parents.value.splice(
        0,
        parents.value.length,
        ...next.parents.map((parent) => normalizeParentForm(parent)),
      )
    },
    { deep: true },
  )

  return { ...form, lifeStatuses }
}
