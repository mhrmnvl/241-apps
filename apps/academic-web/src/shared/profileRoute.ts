export function studentProfilePath(userId: string): string {
  return [
    '',
    'profile',
    'student'.toUpperCase(),
    encodeURIComponent(userId),
  ].join('/')
}
