export function effectivePermissions(permissions: readonly string[]): string[] {
  if (permissions.includes('admissions.read')) {
    return permissions.filter((permission) => permission !== 'admissions.apply')
  }
  return [...permissions]
}

export function resolveHomeRoute(permissions: readonly string[]): string {
  if (permissions.includes('admissions.read')) return '/admin'
  return '/registration'
}

export function deniedRedirect(
  path: string,
  permissions: readonly string[],
): string | { name: 'not-found' } {
  const home = resolveHomeRoute(permissions)
  if (path === home) return { name: 'not-found' }
  return home
}
