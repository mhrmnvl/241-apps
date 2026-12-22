// @vitest-environment happy-dom
import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  extractAdminError,
  extractFileInUseReferences,
  isSchoolUnitNotSetUpError,
} from './errorMessage'

describe('extractAdminError and error helpers', () => {
  it('translates known backend conflict codes to Indonesian copy', () => {
    expect(
      extractAdminError(
        new ServiceRequestError(409, {
          code: 'USER_USERNAME_EXISTS',
          message: 'User username already exists',
        }),
        'Gagal',
      ),
    ).toBe('Username sudah digunakan oleh akun lain.')

    expect(
      extractAdminError(
        new ServiceRequestError(409, {
          code: 'ROLE_ALREADY_ASSIGNED',
          message: 'User already has this role',
        }),
        'Gagal',
      ),
    ).toBe('Pengguna sudah memiliki role tersebut.')

    expect(
      extractAdminError(
        new ServiceRequestError(409, {
          code: 'RELIGION_IN_USE',
          message: 'Religion is referenced by existing profiles',
        }),
        'Gagal',
      ),
    ).toBe('Agama masih digunakan pada data profil dan tidak dapat dihapus.')
  })

  it('extracts FILE_IN_USE references and includes labels in formatted message', () => {
    const body = Object.assign(
      { code: 'FILE_IN_USE', message: 'File is in use' },
      {
        references: [
          { label: 'Berita: Wisuda Tahfidz', isPublic: true },
          { label: 'Halaman: Profil', isPublic: false },
        ],
      },
    )
    const err = new ServiceRequestError(409, body)

    expect(extractFileInUseReferences(err)).toEqual([
      { label: 'Berita: Wisuda Tahfidz', isPublic: true },
      { label: 'Halaman: Profil', isPublic: false },
    ])
    expect(extractAdminError(err, 'Gagal menghapus')).toContain(
      'Berita: Wisuda Tahfidz',
    )
    expect(extractAdminError(err, 'Gagal menghapus')).toContain(
      'Halaman: Profil',
    )
  })

  it('detects 404 school unit not-set-up error specifically', () => {
    expect(
      isSchoolUnitNotSetUpError(
        new ServiceRequestError(404, {
          message: 'School unit has not been set up yet',
        }),
      ),
    ).toBe(true)
    expect(
      isSchoolUnitNotSetUpError(
        new ServiceRequestError(500, {
          message: 'School unit has not been set up yet',
        }),
      ),
    ).toBe(false)
    expect(
      isSchoolUnitNotSetUpError(
        new ServiceRequestError(404, { message: 'Role not found' }),
      ),
    ).toBe(false)
  })

  it('builds multipart FormData payload without casts in uploadFormData', () => {
    const file = new File(['hello'], 'dokumen.pdf', { type: 'application/pdf' })
    const payload = uploadFormData(file)
    expect(payload.body).toEqual({ file: 'dokumen.pdf' })
    const form = payload.bodySerializer()
    expect(form).toBeInstanceOf(FormData)
    expect(form.get('file')).toBe(file)
  })
})
