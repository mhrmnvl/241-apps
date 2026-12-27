import { myDispositionsApi } from '../api/myDispositionsApi'
import type {
  DispositionStatus,
  IncomingLetterUrgency,
  ListMyDispositionsQuery,
  MyDisposition,
  MyDispositionIncomingLetter,
  MyDispositionPaginationMeta,
  UpdateMyDispositionPayload,
} from '../types'

export type {
  DispositionStatus,
  IncomingLetterUrgency,
  ListMyDispositionsQuery,
  MyDisposition,
  MyDispositionIncomingLetter,
  MyDispositionPaginationMeta,
  UpdateMyDispositionPayload,
}

export const myDispositionsService = {
  list: (query?: ListMyDispositionsQuery) => myDispositionsApi.list(query),

  update: (
    id: string,
    payload: UpdateMyDispositionPayload,
  ): Promise<MyDisposition> => myDispositionsApi.update(id, payload),

  downloadIncomingFile: (id: string): Promise<Blob> =>
    myDispositionsApi.downloadIncomingFile(id),
}
