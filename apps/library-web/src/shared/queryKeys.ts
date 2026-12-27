export const queryKeys = {
  categories: ['library', 'categories'] as const,
  classroomClearance: ['library', 'classroom-clearance'] as const,
  classroomClearanceById: <A, B>(classroomId: A, semesterId: B) =>
    ['library', 'classroom-clearance', classroomId, semesterId] as const,
  dashboard: ['library', 'dashboard'] as const,
  fines: ['library', 'fines'] as const,
  finesCollected: <A>(range: A) =>
    ['library', 'fines', 'collected', range] as const,
  finesList: <A>(params: A) => ['library', 'fines', params] as const,
  loans: ['library', 'loans'] as const,
  loansList: <A>(params: A) => ['library', 'loans', params] as const,
  myFines: ['library', 'my-fines'] as const,
  myFinesList: <A>(params: A) => ['library', 'my-fines', params] as const,
  myLoans: ['library', 'my-loans'] as const,
  myLoansList: <A>(params: A) => ['library', 'my-loans', params] as const,
  policies: ['library', 'policies'] as const,
  refBorrowers: <A, B>(borrowerType: A, borrowerSearch: B) =>
    ['library', 'ref-borrowers', borrowerType, borrowerSearch] as const,
  refClassrooms: ['library', 'ref-classrooms'] as const,
  refSemesters: ['library', 'ref-semesters'] as const,
  title: ['library', 'title'] as const,
  titleById: <A>(titleId: A) => ['library', 'title', titleId] as const,
  titleCopies: ['library', 'title-copies'] as const,
  titleCopiesById: <A>(titleId: A) =>
    ['library', 'title-copies', titleId] as const,
  titles: ['library', 'titles'] as const,
  titlesList: <A>(params: A) => ['library', 'titles', params] as const,
}
