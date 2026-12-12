export interface ReferenceRecord {
  id: string
  code?: string
  name: string
  isActive: boolean
}

export interface ReferenceFormPayload {
  code?: string
  name: string
  isActive: boolean
}

export interface PaginatedReferenceQuery {
  page?: number
  limit?: number
  search?: string
  isActive?: boolean
}
