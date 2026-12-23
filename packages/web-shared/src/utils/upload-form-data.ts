export type FormFieldValue =
  string | number | boolean | readonly (string | number)[] | null | undefined

export function uploadFormData(file: File): {
  body: { file: string }
  bodySerializer: () => FormData
}
export function uploadFormData<TFields extends Record<string, FormFieldValue>>(
  file: File,
  fields: TFields,
): { body: { file: string } & TFields; bodySerializer: () => FormData }
export function uploadFormData(
  file: File,
  fields: Record<string, FormFieldValue> = {},
) {
  const form = new FormData()
  form.append('file', file)
  for (const [key, value] of Object.entries(fields)) {
    for (const entry of [value ?? []].flat()) form.append(key, String(entry))
  }
  return { body: { file: file.name, ...fields }, bodySerializer: () => form }
}
