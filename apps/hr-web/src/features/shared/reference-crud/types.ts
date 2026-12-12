export interface ReferenceRecord {
  id: string
  code: string
  name: string
}

export interface ReferenceCreatePayload {
  code: string
  name: string
}

export interface ReferenceUpdatePayload {
  name: string
}
