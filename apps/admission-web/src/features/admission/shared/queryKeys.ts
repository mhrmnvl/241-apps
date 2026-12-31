export const admissionKeys = {
  all: ['admission'] as const,
  public: {
    all: ['admission', 'public'] as const,
    activeWaves: () => ['admission', 'public', 'active-waves'] as const,
    grades: () => ['admission', 'public', 'grades'] as const,
    activeDownloads: () => ['admission', 'public', 'active-downloads'] as const,
    publishedLanding: () => ['admission', 'public', 'landing'] as const,
    communityStories: () => ['admission', 'public', 'stories'] as const,
    publishedAnnouncements: () =>
      ['admission', 'public', 'announcements'] as const,
  },
  reference: {
    formOptions: () => ['admission', 'reference', 'form-options'] as const,
    academicYears: () => ['admission', 'reference', 'academic-years'] as const,
    provinces: () =>
      ['admission', 'reference', 'regions', 'provinces'] as const,
    regionChildren: (code: string) =>
      ['admission', 'reference', 'regions', 'children', code] as const,
  },
  applicant: {
    all: ['admission', 'applicant'] as const,
    myApplication: () => ['admission', 'applicant', 'my-application'] as const,
    notifications: () => ['admission', 'applicant', 'notifications'] as const,
  },
  stats: {
    all: ['admission', 'stats'] as const,
    byYear: (academicYearId?: string) =>
      ['admission', 'stats', academicYearId ?? 'all'] as const,
  },
  applications: {
    all: ['admission', 'applications'] as const,
    list: (params: Record<string, string | number | undefined>) =>
      ['admission', 'applications', 'list', params] as const,
    detail: (id: string) =>
      ['admission', 'applications', 'detail', id] as const,
  },
  waves: {
    all: ['admission', 'waves'] as const,
    options: () => ['admission', 'waves', 'options'] as const,
    list: (params: Record<string, string | number | boolean | undefined>) =>
      ['admission', 'waves', 'list', params] as const,
  },
  announcements: {
    all: ['admission', 'announcements'] as const,
    list: (params: Record<string, string | number | boolean | undefined>) =>
      ['admission', 'announcements', 'list', params] as const,
  },
  bankAccounts: {
    all: ['admission', 'bank-accounts'] as const,
  },
  documentTypes: {
    all: ['admission', 'document-types'] as const,
  },
  downloads: {
    all: ['admission', 'downloads'] as const,
  },
  landingAdmin: {
    all: ['admission', 'landing-admin'] as const,
    draft: () => ['admission', 'landing-admin', 'draft'] as const,
    draftPreview: () =>
      ['admission', 'landing-admin', 'draft-preview'] as const,
  },
  payments: {
    all: ['admission', 'payments'] as const,
    queue: (params: Record<string, string | number | undefined>) =>
      ['admission', 'payments', 'queue', params] as const,
    eligible: (search?: string) =>
      ['admission', 'payments', 'eligible', search ?? ''] as const,
  },
  documentReviews: {
    all: ['admission', 'document-reviews'] as const,
    queue: (params: Record<string, string | number | undefined>) =>
      ['admission', 'document-reviews', 'queue', params] as const,
    detail: (applicationId: string) =>
      ['admission', 'document-reviews', 'detail', applicationId] as const,
  },
  decisions: {
    all: ['admission', 'decisions'] as const,
    queue: (params: Record<string, string | number | undefined>) =>
      ['admission', 'decisions', 'queue', params] as const,
  },
  enrollments: {
    all: ['admission', 'enrollments'] as const,
    queue: (params: Record<string, string | number | undefined>) =>
      ['admission', 'enrollments', 'queue', params] as const,
    nisPreview: (academicYearId: string) =>
      ['admission', 'enrollments', 'nis-preview', academicYearId] as const,
  },
  lateDocuments: {
    all: ['admission', 'late-documents'] as const,
    queue: (params: Record<string, string | number | undefined>) =>
      ['admission', 'late-documents', 'queue', params] as const,
  },
} as const
