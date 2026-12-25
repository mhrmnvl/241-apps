export const queryKeys = {
  approvals: ['inventory', 'approvals'] as const,
  dashboard: ['inventory', 'dashboard'] as const,
  dashboardAssets: ['inventory', 'dashboard', 'assets'] as const,
  referenceData: <A>(key: A) => ['inventory', 'reference-data', key] as const,
}
