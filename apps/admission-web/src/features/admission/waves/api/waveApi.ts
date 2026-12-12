import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateWaveRequest,
  UpdateWaveRequest,
  WaveDto,
  WaveListQuery,
  WaveSummaryDto,
} from '../types'

export async function listWaves(query: WaveListQuery = {}) {
  return unwrapPage<WaveSummaryDto>(
    admissionClient.GET('/admissions/waves', {
      params: { query },
    }),
  )
}

export async function createWave(body: CreateWaveRequest): Promise<WaveDto> {
  return unwrap(admissionClient.POST('/admissions/waves', { body }))
}

export async function updateWave(
  id: string,
  body: UpdateWaveRequest,
): Promise<WaveDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/waves/{id}', {
      params: { path: { id } },
      body,
    }),
  )
}

export async function deleteWave(id: string): Promise<void> {
  await unwrap(
    admissionClient.DELETE('/admissions/waves/{id}', {
      params: { path: { id } },
    }),
  )
}
