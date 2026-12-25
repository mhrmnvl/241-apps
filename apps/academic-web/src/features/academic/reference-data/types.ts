export type ReferenceFieldValue = string | number | boolean | null | undefined

export interface ReferenceRecord {
  id: string
  [key: string]: ReferenceFieldValue
}

export type ReferenceFormValues = Record<string, ReferenceFieldValue>

export interface ReferenceTextField {
  key: string
  kind: 'text'
  label: string
  required?: boolean
  maxLength?: number
  placeholder?: string
  readOnlyOnEdit?: boolean
  options?: readonly { value: string; label: string }[]
}

export interface ReferenceNumberField {
  key: string
  kind: 'number'
  label: string
  required?: boolean
  min?: number
  max?: number
  default?: number
  placeholder?: string
  hint?: string
}

export interface ReferenceBooleanField {
  key: string
  kind: 'boolean'
  label: string
  required?: boolean
  default?: boolean
  trueLabel?: string
  falseLabel?: string
}

export type ReferenceFieldDescriptor =
  ReferenceTextField | ReferenceNumberField | ReferenceBooleanField

export interface ReferenceCrudConfig<
  T extends ReferenceRecord = ReferenceRecord,
  TCreate = ReferenceFormValues,
  TUpdate = TCreate,
> {
  queryKey: readonly string[]
  entityLabel: {
    singular: string
    plural: string
  }
  permissions: {
    canCreate: boolean
    canUpdate: boolean
    canDelete: boolean
  }
  fields: readonly ReferenceFieldDescriptor[]
  list: () => Promise<T[]>
  create: (payload: TCreate) => Promise<T | void>
  update: (id: string, payload: TUpdate) => Promise<T | void>
  remove: (id: string) => Promise<void>
  toCreatePayload: (values: ReferenceFormValues) => TCreate
  toUpdatePayload: (values: ReferenceFormValues) => TUpdate
}
