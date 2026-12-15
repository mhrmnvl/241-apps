export const rdmKeys = {
  all: ['rdm'] as const,
  settings: () => ['rdm', 'settings'] as const,
  account: () => ['rdm', 'account'] as const,
  candidates: (teachingAssignmentId: string) =>
    ['rdm', 'candidates', teachingAssignmentId] as const,
  pushStatus: (semesterId: string) =>
    ['rdm', 'push-status', semesterId] as const,
  exportAssignments: (semesterId: string) =>
    ['rdm', 'export-assignments', semesterId] as const,
}
