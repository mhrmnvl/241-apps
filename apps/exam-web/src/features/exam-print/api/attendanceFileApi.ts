import {
  unwrap,
  unwrapBlob,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { examClient, uploadFormDataWithFields } from '@/shared/api/clients'
import type { AttendanceKind, AttendanceTarget } from '../attendanceFileTypes'

export const attendanceFileApi = {
  upload: (
    eventId: string,
    kind: AttendanceKind,
    target: AttendanceTarget,
    file: File,
  ) =>
    unwrap(
      examClient.PUT('/exam-events/{id}/attendance-files', {
        params: { path: { id: eventId } },
        ...uploadFormDataWithFields(file, {
          kind,
          day: target.day,
          roomId: target.roomId,
          slotId: target.slotId,
        }),
      }),
    ),

  list: (eventId: string, query?: { kind?: AttendanceKind; day?: string }) =>
    unwrap(
      examClient.GET('/exam-events/{id}/attendance-files', {
        params: { path: { id: eventId }, query },
      }),
    ),

  download: (eventId: string, fileId: string) =>
    unwrapBlob(
      examClient.GET('/exam-events/{id}/attendance-files/{fileId}', {
        params: { path: { id: eventId, fileId } },
        parseAs: 'blob',
      }),
    ),
}
