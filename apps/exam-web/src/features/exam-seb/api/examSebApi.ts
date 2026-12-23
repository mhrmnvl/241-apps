import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import type { components } from '@mts241alikhlash/exam-api'
import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { examClient } from '@/shared/api/clients'

type Schemas = components['schemas']

export type SebConfig = Schemas['SebConfigDto']
export type CheckSebResult = Schemas['CheckSebResponseDto']

export interface CreateSebConfigPayload {
  name: string
  configKey: string
  file: File
}

export const examSebApi = {
  list: () => unwrap(examClient.GET('/seb-configs')),

  create: (body: CreateSebConfigPayload) =>
    unwrap(
      examClient.POST(
        '/seb-configs',
        uploadFormData(body.file, {
          name: body.name,
          configKey: body.configKey,
        }),
      ),
    ),

  generate: (body: Schemas['GenerateSebConfigRequest']) =>
    unwrap(examClient.POST('/seb-configs/generate', { body })),

  update: (id: string, body: Schemas['UpdateSebConfigRequest']) =>
    unwrap(
      examClient.PATCH('/seb-configs/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap(
      examClient.DELETE('/seb-configs/{id}', {
        params: { path: { id } },
      }),
    ),

  check: (body: Schemas['CheckSebRequest']): Promise<CheckSebResult> =>
    unwrap(examClient.POST('/seb-configs/check', { body })),
}

export const sebFileUrl = (id: string) => `/public/seb-configs/${id}/file`
