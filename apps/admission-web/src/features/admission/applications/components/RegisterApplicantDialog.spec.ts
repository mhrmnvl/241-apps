// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { registerApplicantSchema } from '../schemas/registerApplicantSchema'
import RegisterApplicantDialog from './RegisterApplicantDialog.vue'

describe('RegisterApplicantDialog and registerApplicantSchema', () => {
  it('allows optional phone while requiring coupled admissionType and targetGradeId', () => {
    expect(
      registerApplicantSchema.safeParse({
        fullName: 'Budi Santoso',
        email: 'budi@example.com',
        phone: '',
        password: 'rahasia panjang',
        passwordConfirm: 'rahasia panjang',
        waveId: 'w-1',
        admissionType: 'NEW',
        targetGradeId: 'g-7',
      }).success,
    ).toBe(true)

    expect(
      registerApplicantSchema.safeParse({
        fullName: 'Budi Santoso',
        email: 'budi@example.com',
        phone: '',
        password: 'rahasia panjang',
        passwordConfirm: 'rahasia panjang',
        waveId: 'w-1',
        admissionType: 'NEW',
        targetGradeId: '',
      }).success,
    ).toBe(false)
  })

  it('renders registration form fields including optional phone and active waves notice when empty', async () => {
    const wrapper = mount(RegisterApplicantDialog, {
      props: {
        open: true,
        waves: [],
        grades: [{ id: 'g-7', level: 7, name: 'Kelas 7' }],
        isSubmitting: false,
        errorMessage: null,
      },
      attachTo: document.body,
    })
    await flushPromises()

    expect(document.body.textContent).toContain('Tambah Pendaftar')
    expect(document.body.textContent).toContain(
      'Tidak ada gelombang yang dibuka saat ini.',
    )
    wrapper.unmount()
  }, 15_000)
})
