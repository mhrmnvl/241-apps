import type { ComputedRef, InjectionKey } from 'vue'

export type FormValue =
  string | number | bigint | boolean | object | null | undefined

export interface FieldMeta {
  valid: boolean
  dirty: boolean
  touched: boolean
}

export interface ProvidedFieldContext {
  name: ComputedRef<string>
  errorMessage: ComputedRef<string | undefined>
  meta: ComputedRef<FieldMeta>
}

export interface ProvidedFormContext {
  getFieldValue: (name: string) => FormValue
  setFieldValue: (
    name: string,
    value: FormValue,
    shouldValidate?: boolean,
  ) => void
  touchField: (name: string) => void
  getFieldError: (name: string) => string | undefined
  isFieldDirty: (name: string) => boolean
  isFieldTouched: (name: string) => boolean
}

export const LABEL_ABOVE_KEY = Symbol() as InjectionKey<boolean>
export const FORM_ITEM_INJECTION_KEY = Symbol() as InjectionKey<string>
export const FORM_CONTEXT_KEY = Symbol() as InjectionKey<ProvidedFormContext>
export const FORM_FIELD_CONTEXT_KEY =
  Symbol() as InjectionKey<ProvidedFieldContext>
