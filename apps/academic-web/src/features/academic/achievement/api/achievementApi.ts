import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  Achievement,
  CompetitionRef,
  SaveAchievementPayload,
} from '../types'

export const achievementApi = {
  list(semesterId: string): Promise<Achievement[]> {
    return unwrap<Achievement[]>(
      academicClient.GET('/achievements', {
        params: { query: { semesterId } },
      }),
    )
  },

  create(body: SaveAchievementPayload): Promise<void> {
    return unwrap<void>(academicClient.POST('/achievements', { body }))
  },

  update(id: string, body: SaveAchievementPayload): Promise<void> {
    return unwrap<void>(
      academicClient.PATCH('/achievements/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  setPublic(ids: string[], isPublic: boolean): Promise<void> {
    return unwrap<void>(
      academicClient.PATCH('/achievements/bulk', { body: { ids, isPublic } }),
    )
  },

  remove(id: string): Promise<void> {
    return unwrap<void>(
      academicClient.DELETE('/achievements/{id}', {
        params: { path: { id } },
      }),
    )
  },

  fields(): Promise<CompetitionRef[]> {
    return fetchAllPages((page, limit) =>
      unwrapPage<CompetitionRef>(
        academicClient.GET('/competition-fields', {
          params: { query: { page, limit } },
        }),
      ),
    )
  },

  levels(): Promise<CompetitionRef[]> {
    return fetchAllPages((page, limit) =>
      unwrapPage<CompetitionRef>(
        academicClient.GET('/competition-levels', {
          params: { query: { page, limit } },
        }),
      ),
    )
  },
}
