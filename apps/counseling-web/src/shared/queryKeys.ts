export const queryKeys = {
  activities: ['counseling', 'activities'] as const,
  activitiesList: <A>(params: A) =>
    ['counseling', 'activities', params] as const,
  activitiesOptions: ['counseling', 'activities', 'options'] as const,
  activity: <A>(activityId: A) =>
    ['counseling', 'activity', activityId] as const,
  case: <A>(caseId: A) => ['counseling', 'case', caseId] as const,
  caseSessions: <A>(id: A) => ['counseling', 'case-sessions', id] as const,
  cases: ['counseling', 'cases'] as const,
  casesList: <A>(params: A) => ['counseling', 'cases', params] as const,
  dashboard: ['counseling', 'dashboard'] as const,
  dashboardBySemesterId: <A>(semesterId: A) =>
    ['counseling', 'dashboard', semesterId] as const,
  ethics: ['counseling', 'ethics'] as const,
  ethicsActiveOptions: ['counseling', 'ethics', 'active-options'] as const,
  ethicsList: <A>(params: A) => ['counseling', 'ethics', params] as const,
  gatePasses: ['counseling', 'gate-passes'] as const,
  gatePassesList: <A>(params: A) =>
    ['counseling', 'gate-passes', params] as const,
  incident: <A>(incidentId: A) =>
    ['counseling', 'incident', incidentId] as const,
  incidents: ['counseling', 'incidents'] as const,
  incidentsForLetterLink: <A, B>(id: A, allowedStudentIds: B) =>
    ['counseling', 'incidents-for-letter-link', id, allowedStudentIds] as const,
  incidentsList: <A>(params: A) => ['counseling', 'incidents', params] as const,
  letter: <A>(id: A) => ['counseling', 'letter', id] as const,
  letterCounters: ['counseling', 'letter-counters'] as const,
  letterCountersByYear: <A>(year: A) =>
    ['counseling', 'letter-counters', year] as const,
  letterSettings: ['counseling', 'letter-settings'] as const,
  letterSigners: ['counseling', 'letter-signers'] as const,
  letterSignersList: <A>(params: A) =>
    ['counseling', 'letter-signers', params] as const,
  letters: ['counseling', 'letters'] as const,
  lettersList: <A>(params: A) => ['counseling', 'letters', params] as const,
  referencesClassrooms: ['counseling', 'references', 'classrooms'] as const,
  referencesEmployees: ['counseling', 'references', 'employees'] as const,
  referencesSchoolProfile: [
    'counseling',
    'references',
    'school-profile',
  ] as const,
  referencesSemesters: ['counseling', 'references', 'semesters'] as const,
  referencesStudentContext: <A>(id: A) =>
    ['counseling', 'references', 'student-context', id] as const,
  referencesStudents: <A, B>(search: A, limit: B) =>
    ['counseling', 'references', 'students', search, limit] as const,
  studentIncidentsForCase: <A>(studentId: A) =>
    ['counseling', 'student-incidents-for-case', studentId] as const,
  studentProfile: <A, B>(studentId: A, semesterId: B) =>
    ['counseling', 'student-profile', studentId, semesterId] as const,
}
