export const dashboardQueryKeys = {
  all: ['assessment', 'dashboard'] as const,
  me: () => [...dashboardQueryKeys.all, 'me'] as const,
  institution: () => [...dashboardQueryKeys.all, 'institution'] as const,
}
