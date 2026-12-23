import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import {
  academicClient,
  admissionClient,
  identityClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@/shared/api/clients'
import { errorStatus } from '@/shared/error'
import type {
  AcademicYearDto,
  AdmissionGradeDto,
  FormOptionsDto,
  RegionNodeDto,
} from '../types'

export async function getFormOptions(): Promise<FormOptionsDto> {
  return unwrap(admissionClient.GET('/admissions/form-options'))
}

export async function getGrades(): Promise<AdmissionGradeDto[]> {
  return unwrap(admissionClient.GET('/admissions/grades'))
}

export async function getAcademicYears(): Promise<AcademicYearDto[]> {
  try {
    return await fetchAllPages((page, limit) =>
      unwrapPage(
        academicClient.GET('/academic-years', {
          params: { query: { page, limit } },
        }),
      ),
    )
  } catch (err: unknown) {
    const status = errorStatus(err)
    if (status === 403 || status === 502 || status === 503 || status === 0) {
      return []
    }
    throw err
  }
}

export async function getProvinces(): Promise<RegionNodeDto[]> {
  return unwrap(identityClient.GET('/regions/provinces'))
}

export async function getRegionChildren(
  code: string,
): Promise<RegionNodeDto[]> {
  return unwrap(
    identityClient.GET('/regions/{code}/children', {
      params: { path: { code } },
    }),
  )
}

export async function getFileBlob(
  fileId: string,
  download = false,
): Promise<Blob> {
  return unwrapBlob(
    admissionClient.GET('/admissions/files/{fileId}', {
      params: {
        path: { fileId },
        query: download ? { download: '1' } : undefined,
      },
      parseAs: 'blob',
    }),
  )
}
