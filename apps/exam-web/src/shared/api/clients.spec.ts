import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { describe, expect, it } from 'vitest'
import {
  ServiceRequestError,
  academicClient,
  examClient,
  employeeClient,
  identityClient,
  studentClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from './clients'

describe('shared api clients', () => {
  it('exports service clients and unwrap helpers', () => {
    expect(examClient).toBeDefined()
    expect(academicClient).toBeDefined()
    expect(studentClient).toBeDefined()
    expect(identityClient).toBeDefined()
    expect(employeeClient).toBeDefined()
    expect(unwrap).toBeTypeOf('function')
    expect(unwrapPage).toBeTypeOf('function')
    expect(unwrapBlob).toBeTypeOf('function')
    expect(ServiceRequestError).toBeTypeOf('function')
  })

  it('builds multipart body and FormData serializer for uploadFormData', () => {
    const file = new File(['hello'], 'soal.docx', {
      type: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
    })

    const result = uploadFormData(file)
    const form = result.bodySerializer()

    expect(result.body).toEqual({ file: 'soal.docx' })
    expect(form).toBeInstanceOf(FormData)
    expect(form.get('file')).toBe(file)
  })

  it('appends defined fields and omits undefined in uploadFormData', () => {
    const file = new File(['abc'], 'import.xlsx', {
      type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    })

    const result = uploadFormData(file, {
      format: 'DOCX',
      dryRun: true,
      count: 3,
      skipped: undefined,
    })
    const form = result.bodySerializer()

    expect(result.body).toEqual({
      file: 'import.xlsx',
      format: 'DOCX',
      dryRun: true,
      count: 3,
      skipped: undefined,
    })
    expect(form.get('file')).toBe(file)
    expect(form.get('format')).toBe('DOCX')
    expect(form.get('dryRun')).toBe('true')
    expect(form.get('count')).toBe('3')
    expect(form.has('skipped')).toBe(false)
  })
})
