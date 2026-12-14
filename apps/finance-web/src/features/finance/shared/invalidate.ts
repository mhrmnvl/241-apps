import type { QueryClient } from '@tanstack/vue-query'

export async function invalidateFinanceLedgerQueries(
  queryClient: QueryClient,
  extraKeys: readonly (readonly string[])[],
): Promise<void> {
  const baseKeys: readonly (readonly string[])[] = [
    ['finance', 'dashboard'],
    ['finance', 'accounts'],
    ['finance', 'cash-accounts'],
    ['finance', 'funds'],
    ['finance', 'journals'],
    ['finance', 'budgets'],
  ]
  const seen = new Set<string>()
  const uniqueKeys: (readonly string[])[] = []
  for (const key of [...extraKeys, ...baseKeys]) {
    const token = key.join(':')
    if (seen.has(token)) continue
    seen.add(token)
    uniqueKeys.push(key)
  }
  await Promise.all(
    uniqueKeys.map((queryKey) => queryClient.invalidateQueries({ queryKey })),
  )
}
