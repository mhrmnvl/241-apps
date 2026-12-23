import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { toast } from 'vue-sonner'
import {
  assessmentClient,
  ServiceRequestError,
  unwrap,
} from '@/shared/api/clients'
import type {
  RdmAccountResponseDto,
  RdmCandidatesResponseDto,
  RdmDownloadResult,
  RdmFillResponseDto,
  RdmImportPreviewDto,
  RdmImportResponseDto,
  RdmKind,
  RdmPushBatchResponseDto,
  RdmPushResponseDto,
  RdmPushStatusRowDto,
  RdmSettingDto,
  ReplaceRdmSettingRequest,
  SaveRdmAccountRequest,
} from '../types'
import { parseAttachmentFilename, rdmErrorMessage } from '../utils/rdmDownload'

export const rdmApi = {
  getCandidates: (
    teachingAssignmentId: string,
  ): Promise<RdmCandidatesResponseDto> =>
    unwrap(
      assessmentClient.GET('/assessment-items/rdm/candidates', {
        params: { query: { teachingAssignmentId } },
      }),
    ),

  downloadWorkbook: async (
    teachingAssignmentId: string,
    kind: RdmKind,
  ): Promise<RdmDownloadResult> => {
    const toastId = toast.loading('Sedang mengunduh template RDM...')
    try {
      const { data, error, response } = await assessmentClient.GET(
        '/assessment-items/rdm/workbook',
        {
          params: { query: { teachingAssignmentId, kind } },
          parseAs: 'blob',
        },
      )
      if (!response.ok || !(data instanceof Blob)) {
        const message =
          error &&
          typeof error === 'object' &&
          'message' in error &&
          typeof error.message === 'string'
            ? error.message
            : undefined
        throw new ServiceRequestError(response.status, { message })
      }
      const fallbackName =
        kind === 'sas' ? 'Nilai SAS.xlsx' : 'Nilai Sumatif.xlsx'
      const fileName = parseAttachmentFilename(
        response.headers.get('content-disposition'),
        fallbackName,
      )
      const rawNotIncluded = response.headers.get('x-rdm-items-not-included')
      const parsedCount = rawNotIncluded ? Number(rawNotIncluded) : 0
      const itemsNotIncluded =
        Number.isFinite(parsedCount) && parsedCount > 0 ? parsedCount : 0

      downloadBlob(data, fileName)
      toast.success('File berhasil diunduh.', { id: toastId })
      if (itemsNotIncluded > 0) {
        toast.warning(
          `${itemsNotIncluded} penilaian tidak muat di file ini karena batas 15 kolom RDM.`,
        )
      }
      return { fileName, itemsNotIncluded }
    } catch (err) {
      toast.error(rdmErrorMessage(err, 'Gagal mengunduh file nilai RDM.'), {
        id: toastId,
      })
      throw err
    }
  },

  fillTemplate: (payload: {
    teachingAssignmentId: string
    file: File
    itemIds?: string[]
  }): Promise<RdmFillResponseDto> =>
    unwrap(
      assessmentClient.POST(
        '/assessment-items/rdm/fill',
        uploadFormData(payload.file, {
          teachingAssignmentId: payload.teachingAssignmentId,
          itemIds: payload.itemIds,
        }),
      ),
    ),

  previewImport: (payload: {
    teachingAssignmentId: string
    file: File
  }): Promise<RdmImportPreviewDto> =>
    unwrap(
      assessmentClient.POST(
        '/assessment-items/rdm/import/preview',
        uploadFormData(payload.file, {
          teachingAssignmentId: payload.teachingAssignmentId,
        }),
      ),
    ),

  confirmImport: (payload: {
    teachingAssignmentId: string
    file: File
  }): Promise<RdmImportResponseDto> =>
    unwrap(
      assessmentClient.POST(
        '/assessment-items/rdm/import',
        uploadFormData(payload.file, {
          teachingAssignmentId: payload.teachingAssignmentId,
        }),
      ),
    ),

  getSettings: (): Promise<RdmSettingDto> =>
    unwrap(assessmentClient.GET('/assessment-settings/rdm')),

  updateSettings: (payload: ReplaceRdmSettingRequest): Promise<RdmSettingDto> =>
    unwrap(
      assessmentClient.PUT('/assessment-settings/rdm', {
        body: payload,
      }),
    ),

  getAccount: (): Promise<RdmAccountResponseDto> =>
    unwrap(assessmentClient.GET('/assessment-items/rdm/account')),

  saveAccount: (
    payload: SaveRdmAccountRequest,
  ): Promise<RdmAccountResponseDto> =>
    unwrap(
      assessmentClient.PUT('/assessment-items/rdm/account', {
        body: payload,
      }),
    ),

  push: (
    teachingAssignmentId: string,
    confirmResend: boolean,
  ): Promise<RdmPushResponseDto> =>
    unwrap(
      assessmentClient.POST(
        '/assessment-items/rdm/push/{teachingAssignmentId}',
        {
          params: { path: { teachingAssignmentId } },
          body: { confirmResend },
        },
      ),
    ),

  pushAll: (
    semesterId: string,
    confirmResend: boolean,
  ): Promise<RdmPushBatchResponseDto> =>
    unwrap(
      assessmentClient.POST('/assessment-items/rdm/push-all', {
        body: { semesterId, confirmResend },
      }),
    ),

  pushStatus: (semesterId: string): Promise<RdmPushStatusRowDto[]> =>
    unwrap(
      assessmentClient.GET('/assessment-items/rdm/push-status', {
        params: { query: { semesterId } },
      }),
    ),
}
