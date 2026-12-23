export function effectivePermissions(permissions: readonly string[]): string[] {
  if (permissions.includes('admissions.read')) {
    return permissions.filter((permission) => permission !== 'admissions.apply')
  }
  return [...permissions]
}

export function resolveHomeRoute(
  permissions: readonly string[],
): string | { name: 'not-found' } {
  if (permissions.includes('admissions.read')) return '/admin'
  if (permissions.includes('admissions.apply')) return '/registration'
  return { name: 'not-found' }
}
