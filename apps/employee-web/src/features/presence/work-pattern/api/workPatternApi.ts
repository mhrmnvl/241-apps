import { presenceClient, unwrap } from '@/shared/api/clients'
import type {
  AttendancePeriod,
  BulkNonWorkingDayItem,
  CreateWorkPatternAssignmentInput,
  CreateWorkPatternInput,
  NonWorkingDay,
  NonWorkingDayImportResult,
  UpdateWorkPatternInput,
  WorkPattern,
  WorkPatternAssignment,
  WorkPatternDay,
  WorkPatternSummary,
} from '../types'

export const workPatternApi = {
  listPatterns(): Promise<WorkPattern[]> {
    return unwrap(presenceClient.GET('/presence/work-patterns'))
  },

  createPattern(body: CreateWorkPatternInput): Promise<WorkPatternSummary> {
    return unwrap(presenceClient.POST('/presence/work-patterns', { body }))
  },

  updatePattern(
    id: string,
    body: UpdateWorkPatternInput,
  ): Promise<WorkPatternSummary> {
    return unwrap(
      presenceClient.PATCH('/presence/work-patterns/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  replacePatternDays(id: string, days: WorkPatternDay[]) {
    return unwrap(
      presenceClient.PUT('/presence/work-patterns/{id}/days', {
        params: { path: { id } },
        body: { days },
      }),
    )
  },

  deletePattern(id: string): Promise<WorkPatternSummary> {
    return unwrap(
      presenceClient.DELETE('/presence/work-patterns/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listAssignments(): Promise<WorkPatternAssignment[]> {
    return unwrap(presenceClient.GET('/presence/work-pattern-assignments'))
  },

  createAssignment(
    body: CreateWorkPatternAssignmentInput,
  ): Promise<WorkPatternAssignment> {
    return unwrap(
      presenceClient.POST('/presence/work-pattern-assignments', { body }),
    )
  },

  listNonWorkingDays(year: number): Promise<NonWorkingDay[]> {
    return unwrap(
      presenceClient.GET('/presence/non-working-days', {
        params: {
          query: {
            fromDate: `${year}-01-01`,
            toDate: `${year}-12-31`,
          },
        },
      }),
    )
  },

  bulkImportNonWorkingDays(
    days: BulkNonWorkingDayItem[],
  ): Promise<NonWorkingDayImportResult> {
    return unwrap(
      presenceClient.POST('/presence/non-working-days/bulk', {
        body: { days },
      }),
    )
  },

  deleteNonWorkingDay(id: string): Promise<NonWorkingDay> {
    return unwrap(
      presenceClient.DELETE('/presence/non-working-days/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listPeriods(year: number): Promise<AttendancePeriod[]> {
    return unwrap(
      presenceClient.GET('/presence/periods', {
        params: { query: { year } },
      }),
    )
  },

  closePeriod(year: number, month: number): Promise<AttendancePeriod> {
    return unwrap(
      presenceClient.POST('/presence/periods/{year}/{month}/close', {
        params: { path: { year, month } },
      }),
    )
  },
}
