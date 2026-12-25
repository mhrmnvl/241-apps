export function filterOptions<T extends string>(
  allLabel: string,
  labels: Record<T, string>,
): { value: T | 'ALL'; label: string }[] {
  return [
    { value: 'ALL', label: allLabel },
    ...(Object.keys(labels) as T[]).map((value) => ({
      value,
      label: labels[value],
    })),
  ]
}
