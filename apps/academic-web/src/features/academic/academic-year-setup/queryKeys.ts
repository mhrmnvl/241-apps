export const setupKeys = {
  progress: (target: string, source: string) =>
    ['academic', 'year-setup', target, source] as const,
  academic: ['academic'] as const,
}
