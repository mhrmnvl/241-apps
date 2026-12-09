import { computed, getCurrentInstance, provide, reactive, ref } from 'vue'
import type { ComputedRef, Ref } from 'vue'
import { FORM_CONTEXT_KEY } from './injectionKeys'
import type { ProvidedFormContext } from './injectionKeys'
import { parseFormSchema } from './toTypedSchema'
import type { FormSchema } from './toTypedSchema'

type PathToken = string | number

function parsePath(path: string): PathToken[] {
  const tokens: PathToken[] = []
  for (const match of path.matchAll(/([^.[\]]+)|\[(\d+)\]/g)) {
    if (match[2] !== undefined) tokens.push(Number(match[2]))
    else if (match[1] !== undefined) tokens.push(match[1])
  }
  return tokens
}

function getByPath(source: Record<string, unknown>, path: string): unknown {
  if (!path.includes('.') && !path.includes('[')) return source[path]
  let current: unknown = source
  for (const token of parsePath(path)) {
    if (
      current === null ||
      current === undefined ||
      typeof current !== 'object'
    )
      return undefined
    current = (current as Record<PathToken, unknown>)[token]
  }
  return current
}

function setByPath(
  target: Record<string, unknown>,
  path: string,
  value: unknown,
): void {
  if (!path.includes('.') && !path.includes('[')) {
    target[path] = value
    return
  }
  const tokens = parsePath(path)
  let current: Record<PathToken, unknown> = target
  for (let i = 0; i < tokens.length - 1; i += 1) {
    const token = tokens[i]!
    const nextToken = tokens[i + 1]
    const existing = current[token]
    if (
      existing === null ||
      existing === undefined ||
      typeof existing !== 'object'
    ) {
      current[token] = typeof nextToken === 'number' ? [] : {}
    }
    current = current[token] as Record<PathToken, unknown>
  }
  const leaf = tokens[tokens.length - 1]
  if (leaf !== undefined) current[leaf] = value
}

function cloneRecord<T extends Record<string, unknown>>(source: T): T {
  const result: Record<string, unknown> = {}
  for (const [key, value] of Object.entries(source)) {
    if (Array.isArray(value)) {
      result[key] = value.map((item) =>
        item && typeof item === 'object'
          ? cloneRecord(item as Record<string, unknown>)
          : item,
      )
    } else if (value instanceof Date) {
      result[key] = new Date(value.getTime())
    } else if (value && typeof value === 'object') {
      result[key] = cloneRecord(value as Record<string, unknown>)
    } else {
      result[key] = value
    }
  }
  return result as T
}

function replaceRecord(
  target: Record<string, unknown>,
  next: Record<string, unknown>,
): void {
  for (const key of Object.keys(target)) {
    if (!(key in next)) delete target[key]
  }
  for (const [key, value] of Object.entries(next)) {
    target[key] = value
  }
}

export interface UseFormOptions<
  TValues extends Record<string, unknown>,
  TOutput = TValues,
> {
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
  TValues extends Record<string, unknown> = Record<string, unknown>,
  TOutput = TValues,
> {
  values: TValues
  errors: ComputedRef<Partial<Record<string, string>>>
  meta: ComputedRef<{ valid: boolean; dirty: boolean; touched: boolean }>
  isSubmitting: Ref<boolean>
  setValues: (partial: Partial<TValues>, shouldValidate?: boolean) => void
  setFieldValue: (
    name: string,
    value: unknown,
    shouldValidate?: boolean,
  ) => void
  resetForm: (state?: { values?: Partial<TValues> }) => void
  validate: () => Promise<FormValidationResult<TOutput>>
  validateField: (name: string) => Promise<{ valid: boolean; errors: string[] }>
  handleSubmit: (
    onValid: (values: TOutput) => unknown,
    onInvalid?: (ctx: { errors: Partial<Record<string, string>> }) => unknown,
  ) => (event?: Event) => Promise<void>
}

export function useForm<
  TValues extends Record<string, unknown> = Record<string, unknown>,
  TOutput = TValues,
>(
  options: UseFormOptions<TValues, TOutput> = {},
): FormContext<TValues, TOutput> {
  let baseline = cloneRecord(
    (options.initialValues ?? {}) as Record<string, unknown>,
  )
  const values = reactive(cloneRecord(baseline)) as Record<string, unknown>
  const errorMap = ref<Record<string, string>>({})
  const touchedMap = ref<Record<string, boolean>>({})
  const submitCount = ref(0)
  const isSubmitting = ref(false)

  async function runSchema(): Promise<FormValidationResult<TOutput>> {
    if (!options.validationSchema) {
      return { valid: true, errors: {}, values: values as unknown as TOutput }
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
    value: unknown,
    shouldValidate?: boolean,
  ): void {
    setByPath(values, name, value)
    const validateNow =
      shouldValidate ??
      (submitCount.value > 0 ||
        Boolean(touchedMap.value[name]) ||
        Boolean(errorMap.value[name]))
    if (validateNow) void validateField(name)
  }

  function setValues(partial: Partial<TValues>, shouldValidate = false): void {
    for (const [key, value] of Object.entries(partial)) {
      values[key] = value
    }
    if (shouldValidate) void validate()
  }

  function resetForm(state?: { values?: Partial<TValues> }): void {
    baseline = cloneRecord(
      (state?.values ?? options.initialValues ?? {}) as Record<string, unknown>,
    )
    replaceRecord(values, cloneRecord(baseline))
    errorMap.value = {}
    touchedMap.value = {}
    submitCount.value = 0
  }

  function touchField(name: string): void {
    if (!touchedMap.value[name]) {
      touchedMap.value = { ...touchedMap.value, [name]: true }
    }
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
    resetForm,
    validate,
    validateField,
    handleSubmit,
  }
}
