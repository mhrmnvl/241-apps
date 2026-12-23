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

  create(body: SaveAchievementPayload): Promise<Achievement> {
    return unwrap<Achievement>(academicClient.POST('/achievements', { body }))
  },

  update(id: string, body: SaveAchievementPayload): Promise<Achievement> {
    return unwrap<Achievement>(
      academicClient.PATCH('/achievements/{id}', {
        params: { path: { id } },
        body,
      }),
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
