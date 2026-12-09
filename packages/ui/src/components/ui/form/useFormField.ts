import { computed, inject } from 'vue'
import {
  FORM_FIELD_CONTEXT_KEY,
  FORM_ITEM_INJECTION_KEY,
} from './injectionKeys'

export function useFormField() {
  const fieldContext = inject(FORM_FIELD_CONTEXT_KEY)
  const fieldItemContext = inject(FORM_ITEM_INJECTION_KEY)

  if (!fieldContext)
    throw new Error('useFormField should be used within <FormField>')

  const { name, errorMessage: error, meta } = fieldContext
  const id = fieldItemContext

  const fieldState = {
    valid: computed(() => meta.value.valid),
    isDirty: computed(() => meta.value.dirty),
    isTouched: computed(() => meta.value.touched),
    error,
  }

  return {
    id,
    name,
    formItemId: `${id}-form-item`,
    formDescriptionId: `${id}-form-item-description`,
    formMessageId: `${id}-form-item-message`,
    ...fieldState,
  }
}
