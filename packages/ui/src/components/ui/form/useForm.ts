import { computed, getCurrentInstance, provide, reactive, ref } from 'vue'
import type { ComputedRef, Ref } from 'vue'
import { cloneRecord, getByPath, replaceRecord, setByPath } from './formRecord'
import type { FormRecord } from './formRecord'
import { FORM_CONTEXT_KEY } from './injectionKeys'
import type { FormValue, ProvidedFormContext } from './injectionKeys'
import { parseFormSchema } from './toTypedSchema'
import type { FormSchema } from './toTypedSchema'

type FormShape = Record<string, unknown>

export interface UseFormOptions<TValues extends FormShape, TOutput = TValues> {
  validationSchema?: FormSchema<TValues, TOutput>
  initialValues?: Partial<TValues>
  keepValuesOnUnmount?: boolean
}

export interface FormValidationResult<TOutput> {
  valid: boolean
  errors: Partial<Record<string, string>>
  values?: TOutput
}

export interface FormContext<
  TValues extends FormShape = FormShape,
  TOutput = TValues,
> {
  values: TValues
  errors: ComputedRef<Partial<Record<string, string>>>
  meta: ComputedRef<{ valid: boolean; dirty: boolean; touched: boolean }>
  isSubmitting: Ref<boolean>
  setValues: (partial: Partial<TValues>, shouldValidate?: boolean) => void
  setFieldValue: (
    name: string,
    value: FormValue,
    shouldValidate?: boolean,
  ) => void
  setFieldError: (name: string, message: string) => void
  resetForm: (state?: { values?: Partial<TValues> }) => void
  validate: () => Promise<FormValidationResult<TOutput>>
  validateField: (name: string) => Promise<{ valid: boolean; errors: string[] }>
  handleSubmit: (
    onValid: (values: TOutput) => unknown,
    onInvalid?: (ctx: { errors: Partial<Record<string, string>> }) => unknown,
  ) => (event?: Event) => Promise<void>
}

export function useForm<
  TValues extends FormShape = FormShape,
  TOutput = TValues,
>(
  options: UseFormOptions<TValues, TOutput> = {},
): FormContext<TValues, TOutput> {
  let baseline = cloneRecord((options.initialValues ?? {}) as FormRecord)
  const values: FormRecord = reactive(cloneRecord(baseline))
  const errorMap = ref<Record<string, string>>({})
  const touchedMap = ref<Record<string, boolean>>({})
  const refusedFields = new Set<string>()
  const submitCount = ref(0)
  const isSubmitting = ref(false)

  async function runSchema(): Promise<FormValidationResult<TOutput>> {
    if (!options.validationSchema) {
      return { valid: true, errors: {} }
    }
    const parsed = await parseFormSchema(options.validationSchema, values)
    const nextErrors: Record<string, string> = {}
    for (const issue of parsed.errors) {
      const path = issue.path ?? ''
      if (!(path in nextErrors) && issue.errors[0]) {
        nextErrors[path] = issue.errors[0]
      }
    }
    return {
      valid: parsed.errors.length === 0,
      errors: nextErrors,
      values: parsed.value,
    }
  }

  async function validate(): Promise<FormValidationResult<TOutput>> {
    const result = await runSchema()
    refusedFields.clear()
    errorMap.value = { ...(result.errors as Record<string, string>) }
    return result
  }

  async function validateField(
    name: string,
  ): Promise<{ valid: boolean; errors: string[] }> {
    const result = await runSchema()
    const message = result.errors[name]
    const next = { ...errorMap.value }
    if (message) next[name] = message
    else delete next[name]
    errorMap.value = next
    return { valid: !message, errors: message ? [message] : [] }
  }

  function setFieldValue(
    name: string,
    value: FormValue,
    shouldValidate?: boolean,
  ): void {
    setByPath(values, name, value)
    refusedFields.delete(name)
    const validateNow =
      shouldValidate ??
      (submitCount.value > 0 ||
        Boolean(touchedMap.value[name]) ||
        Boolean(errorMap.value[name]))
    if (validateNow) void validateField(name)
  }

  function setValues(partial: Partial<TValues>, shouldValidate = false): void {
    Object.assign(values, partial)
    if (shouldValidate) void validate()
  }

  function setFieldError(name: string, message: string): void {
    refusedFields.add(name)
    errorMap.value = { ...errorMap.value, [name]: message }
  }

  function resetForm(state?: { values?: Partial<TValues> }): void {
    baseline = cloneRecord(
      (state?.values ?? options.initialValues ?? {}) as FormRecord,
    )
    replaceRecord(values, cloneRecord(baseline))
    refusedFields.clear()
    errorMap.value = {}
    touchedMap.value = {}
    submitCount.value = 0
  }

  function touchField(name: string): void {
    if (!touchedMap.value[name]) {
      touchedMap.value = { ...touchedMap.value, [name]: true }
    }
    if (refusedFields.has(name)) return
    if (submitCount.value > 0 || errorMap.value[name]) {
      void validateField(name)
    }
  }

  function isFieldDirty(name: string): boolean {
    return getByPath(values, name) !== getByPath(baseline, name)
  }

  function handleSubmit(
    onValid: (parsedValues: TOutput) => unknown,
    onInvalid?: (ctx: { errors: Partial<Record<string, string>> }) => unknown,
  ): (event?: Event) => Promise<void> {
    return async (event?: Event) => {
      event?.preventDefault()
      submitCount.value += 1
      const result = await validate()
      if (!result.valid) {
        await onInvalid?.({ errors: result.errors })
        return
      }
      isSubmitting.value = true
      try {
        await onValid((result.values ?? values) as TOutput)
      } finally {
        isSubmitting.value = false
      }
    }
  }

  const errors = computed<Partial<Record<string, string>>>(() => errorMap.value)
  const meta = computed(() => ({
    valid: Object.keys(errorMap.value).length === 0,
    dirty: JSON.stringify(values) !== JSON.stringify(baseline),
    touched: Object.values(touchedMap.value).some(Boolean),
  }))

  const provided: ProvidedFormContext = {
    getFieldValue: (name) => getByPath(values, name),
    setFieldValue,
    touchField,
    getFieldError: (name) => errorMap.value[name],
    isFieldDirty,
    isFieldTouched: (name) => Boolean(touchedMap.value[name]),
  }

  if (getCurrentInstance()) {
    provide(FORM_CONTEXT_KEY, provided)
  }

  return {
    values: values as TValues,
    errors,
    meta,
    isSubmitting,
    setValues,
    setFieldValue,
    setFieldError,
    resetForm,
    validate,
    validateField,
    handleSubmit,
  }
}
