export type ReferenceListKey =
  | 'academicYears'
  | 'semesters'
  | 'classrooms'
  | 'subjects'
  | 'grades'
  | 'teachers'
  | 'positions'
  | 'positionCategories'
  | 'employmentTypes'
  | 'religions'
  | 'bloodTypes'
  | 'occupations'
  | 'educationLevels'
  | 'employees'
  | 'students'
  | 'calendarTypes'
  | 'inventoryMetadata'
  | 'admissionWaves'
  | 'admissionFormOptions'
  | 'portalCategories'
  | 'portalPublicCategories'

export type ReferenceListStatus = 'idle' | 'loading' | 'ready' | 'failed'

export interface ReferenceRecord {
  id: string
  code?: string
  name: string
  isActive?: boolean
}

export interface ReferenceFormPayload {
  code: string
  name: string
  isActive: boolean
}
