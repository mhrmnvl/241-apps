// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Extracurricular } from '../types'

const api = vi.hoisted(() => ({
  create: vi.fn().mockResolvedValue({}),
  update: vi.fn().mockResolvedValue({}),
}))

vi.mock('../api/extracurricularApi', () => ({
  extracurricularApi: api,
}))

import ExtracurricularFormDialog from './ExtracurricularFormDialog.vue'

async function openDialog(item: Extracurricular | null) {
  const wrapper = mount(ExtracurricularFormDialog, {
    props: {
      open: false,
      item,
      employees: [],
      canReadEmployees: true,
    },
    attachTo: document.body,
  })
  await wrapper.setProps({ open: true })
  await flushPromises()
  return wrapper
}

function nameInput(): HTMLInputElement {
  const input = document.querySelector<HTMLInputElement>(
    'input[maxlength="100"]',
  )
  if (!input) throw new Error('Name input not found')
  return input
}

async function submitForm() {
  const form = document.querySelector('form')
  if (!form) throw new Error('Form not found')
  form.dispatchEvent(new Event('submit'))
  await flushPromises()
}

afterEach(() => {
  vi.clearAllMocks()
  document.body.innerHTML = ''
})

describe('ExtracurricularFormDialog', () => {
  it('names the information published on the public site', async () => {
    await openDialog(null)
    expect(document.querySelector('[role="dialog"]')?.textContent).toContain(
      'Nama, deskripsi, dan jadwal latihan tampil di situs.',
    )
  })
  it('refuses an empty name without calling the api', async () => {
    await openDialog(null)
    await submitForm()

    await vi.waitFor(() =>
      expect(document.body.textContent).toContain(
        'Nama ekstrakurikuler wajib diisi',
      ),
    )
    expect(api.create).not.toHaveBeenCalled()
  })

  it('creates with a trimmed name and no supervisor', async () => {
    const wrapper = await openDialog(null)
    const input = nameInput()
    input.value = '  Pramuka '
    input.dispatchEvent(new Event('input'))
    await flushPromises()
    await submitForm()

    await vi.waitFor(() =>
      expect(api.create).toHaveBeenCalledWith({
        name: 'Pramuka',
        description: null,
        supervisorEmployeeId: null,
        schedules: [],
      }),
    )
    expect(wrapper.emitted('saved')).toHaveLength(1)
  })

  it('updates an existing extracurricular keeping its schedules', async () => {
    await openDialog({
      id: 'ex-1',
      name: 'Pramuka',
      description: null,
      supervisorEmployeeId: 'emp-1',
      memberCount: 5,
      schedules: [
        {
          id: 'sch-1',
          dayOfWeek: 6,
          startTime: '14:00',
          endTime: '15:30',
          place: ' Lapangan ',
        },
      ],
    })
    await submitForm()

    await vi.waitFor(() =>
      expect(api.update).toHaveBeenCalledWith('ex-1', {
        name: 'Pramuka',
        description: null,
        supervisorEmployeeId: 'emp-1',
        schedules: [
          {
            dayOfWeek: 6,
            startTime: '14:00',
            endTime: '15:30',
            place: 'Lapangan',
          },
        ],
      }),
    )
  })

  it('refuses a schedule that ends before it starts', async () => {
    await openDialog({
      id: 'ex-1',
      name: 'Pramuka',
      description: null,
      supervisorEmployeeId: null,
      memberCount: 0,
      schedules: [
        {
          id: 'sch-1',
          dayOfWeek: 6,
          startTime: '15:30',
          endTime: '14:00',
          place: null,
        },
      ],
    })
    await submitForm()

    await vi.waitFor(() =>
      expect(document.body.textContent).toContain(
        'Jam selesai harus setelah jam mulai.',
      ),
    )
    expect(api.update).not.toHaveBeenCalled()
  })
})
