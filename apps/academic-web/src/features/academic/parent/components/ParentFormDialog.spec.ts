// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import type { Parent } from '../types'
import { createParentColumns } from './parentColumns'
import ParentFormDialog from './ParentFormDialog.vue'

const parent: Parent = {
  id: 'parent-1',
  name: 'Mahmud',
  occupationId: 'occupation-1',
  occupation: { id: 'occupation-1', name: 'Petani' },
  income: null,
  personal: {
    nik: '3204010000000001',
    birthPlace: 'Garut',
    birthDate: '1978-05-14',
    email: null,
    phone: '081234567890',
  },
}

async function editParent(editData: Parent) {
  const wrapper = mount(ParentFormDialog, {
    attachTo: document.body,
    props: {
      open: true,
      formError: null,
      isSaving: false,
      editData,
      occupations: [],
      canReadOccupations: false,
    },
  })
  await flushPromises()
  return wrapper
}

async function save(name: string) {
  const input = document.querySelector<HTMLInputElement>('input[name="name"]')
  if (!input) throw new Error('name field missing')
  input.value = name
  input.dispatchEvent(new Event('input', { bubbles: true }))
  await flushPromises()
  document
    .querySelector('#parent-form')
    ?.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }))
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
  const confirm = [...document.querySelectorAll('button')].find((button) =>
    button.textContent?.includes('Ya, Simpan'),
  )
  confirm?.click()
  await flushPromises()
}

describe('ParentFormDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('leaves hidden personal data out of a change', async () => {
    const wrapper = await editParent({ ...parent, personal: null })
    expect(document.body.textContent).toContain('Data pribadi disembunyikan')
    expect(document.querySelector('input[name="personal.nik"]')).toBeNull()

    await save('Mahmud Hidayat')
    expect(wrapper.emitted('update')).toEqual([
      [{ name: 'Mahmud Hidayat', occupationId: 'occupation-1', income: null }],
    ])
  })

  it('changes personal data for a user who may read it', async () => {
    const wrapper = await editParent(parent)
    await save('Mahmud Hidayat')
    expect(wrapper.emitted('update')).toEqual([
      [
        {
          name: 'Mahmud Hidayat',
          occupationId: 'occupation-1',
          income: null,
          ...parent.personal,
        },
      ],
    ])
  })
})

describe('createParentColumns', () => {
  it('shows personal data only with the permission', () => {
    const ids = (canReadPersonal: boolean) =>
      createParentColumns({ canReadPersonal, showActions: false }).map(
        (column) => column.id,
      )
    expect(ids(false)).toEqual(['name', 'occupation', 'income', 'children'])
    expect(ids(true)).toEqual([
      'name',
      'nik',
      'birthPlaceDate',
      'phone',
      'occupation',
      'income',
      'children',
    ])
  })
})
