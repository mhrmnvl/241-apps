import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  AnnouncementDto,
  AnnouncementListQuery,
  CreateAnnouncementRequest,
  UpdateAnnouncementRequest,
} from '../types'

export async function listAnnouncements(query: AnnouncementListQuery = {}) {
  return unwrapPage<AnnouncementDto>(
    admissionClient.GET('/admissions/manage-announcements', {
      params: { query },
    }),
  )
}

export async function createAnnouncement(
  body: CreateAnnouncementRequest,
): Promise<AnnouncementDto> {
  return unwrap(
    admissionClient.POST('/admissions/manage-announcements', { body }),
  )
}

export async function updateAnnouncement(
  id: string,
  body: UpdateAnnouncementRequest,
): Promise<AnnouncementDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/manage-announcements/{id}', {
      params: { path: { id } },
      body,
    }),
  )
}

export async function deleteAnnouncement(id: string): Promise<void> {
  await unwrap(
    admissionClient.DELETE('/admissions/manage-announcements/{id}', {
      params: { path: { id } },
    }),
  )
}

export async function publishAnnouncement(
  id: string,
): Promise<AnnouncementDto> {
  return unwrap(
    admissionClient.POST('/admissions/manage-announcements/{id}/publish', {
      params: { path: { id } },
    }),
  )
}
