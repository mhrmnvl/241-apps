// @vitest-environment happy-dom
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { mountLoaded, mountWithQueries } from '@/test/prayerCalendar'
import {
  EMPTY_ADMISSION,
  SAMPLE_ADMISSION,
  SAMPLE_TITLES,
} from '@/test/servedParts'
import { landingApi } from '../api/landingApi'
import type { PublicAdmission } from '../types'
import LandingAdmissionSection from './LandingAdmissionSection.vue'
import LandingDownloadsSection from './LandingDownloadsSection.vue'
import LandingFaqSection from './LandingFaqSection.vue'
import LandingLibrarySection from './LandingLibrarySection.vue'
import LandingVisitorGuide from './LandingVisitorGuide.vue'

const FAQ = { identity: null, serviceHours: null, curriculumName: null }

function serve(admission: Partial<PublicAdmission>) {
  return vi
    .spyOn(landingApi, 'getAdmission')
    .mockResolvedValue({ ...EMPTY_ADMISSION, ...admission })
}

function serveTitles(titles = SAMPLE_TITLES) {
  return vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue(titles)
}

enableAutoUnmount(afterEach)
beforeEach(() => localStorage.clear())
afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('admission', () => {
  const documents = SAMPLE_ADMISSION.documents

  it('shows the steps and the open wave of the admission app', async () => {
    serve(SAMPLE_ADMISSION)
    const wrapper = await mountLoaded(LandingAdmissionSection)
    expect(
      wrapper.findAll('.admission-step h3').map((title) => title.text()),
    ).toEqual(['Buat akun', 'Isi formulir', 'Kirim'])
    const wave = wrapper.get('.admission-wave').text()
    expect(wave).toContain('Gelombang 1')
    expect(wave).toContain('Tahun ajaran 2027/2028')
    expect(wave).toMatch(/1 Desember 2026.+31 Januari 2027/)
    expect(wave).toContain('40 kursi')
    expect(wave).toMatch(/Rp\s?150\.000/)
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('says that a wave is full and that a free one costs nothing', async () => {
    const [wave] = SAMPLE_ADMISSION.waves ?? []
    if (!wave) throw new Error('The sample needs a wave')
    serve({ waves: [{ ...wave, remainingQuota: 0, registrationFee: 0 }] })
    const text = (await mountLoaded(LandingAdmissionSection))
      .get('.admission-wave')
      .text()
    expect(text).toContain('Sudah penuh')
    expect(text).toContain('Gratis')
  })

  it('says that registration is closed without any date', async () => {
    serve({ waves: [], documents })
    const text = (await mountLoaded(LandingAdmissionSection)).text()
    expect(text).toContain('Pendaftaran sedang ditutup')
    expect(text).not.toMatch(/\b20\d\d\b/)
  })

  it('never calls it closed when the waves are not known', async () => {
    serve({ steps: SAMPLE_ADMISSION.steps })
    const wrapper = await mountLoaded(LandingAdmissionSection)
    expect(wrapper.text()).not.toContain('ditutup')
    expect(wrapper.text()).toContain('Buka situs PPDB')
    expect(wrapper.find('.checklist-count').exists()).toBe(false)
  })

  it('goes away when nothing is known or the server is down', async () => {
    serve({ questions: SAMPLE_ADMISSION.questions })
    const empty = await mountLoaded(LandingAdmissionSection)
    expect(empty.find('section').exists()).toBe(false)
    vi.spyOn(landingApi, 'getAdmission').mockRejectedValue(new Error('down'))
    const down = mountWithQueries(LandingAdmissionSection)
    expect(down.get('#ppdb').text()).toContain('Memuat')
    await flushPromises()
    expect(down.find('section').exists()).toBe(false)
  })

  it('counts only what is required and remembers it by name', async () => {
    serve({ waves: SAMPLE_ADMISSION.waves, documents })
    const wrapper = await mountLoaded(LandingAdmissionSection)
    const count = () => wrapper.get('.checklist-count').text()
    const press = (place: number) =>
      wrapper.findAll('[role="checkbox"]')[place]?.trigger('click')
    const group = (name: string) =>
      wrapper.get(`[role="group"][aria-label="${name}"]`).text()
    expect(group('Berkas yang bisa menyusul')).toContain('Ijazah')
    expect(group('Berkas pendukung')).toContain('Piagam')
    expect(wrapper.text()).not.toContain('(')
    await press(3)
    expect(count()).toBe('0 dari 2 berkas wajib siap')
    await press(0)
    expect(count()).toBe('1 dari 2 berkas wajib siap')
    const again = await mountLoaded(LandingAdmissionSection)
    expect(again.get('.checklist-count').text()).toBe(
      '1 dari 2 berkas wajib siap',
    )
    await press(1)
    expect(count()).toBe('Semua berkas wajib siap. Silakan mendaftar.')
  })

  it.each([null, [], [{ remainingQuota: 0 }]])(
    'does not invite applicants without an available seat (%j)',
    async (availability) => {
      const [wave] = SAMPLE_ADMISSION.waves ?? []
      if (!wave) throw new Error('The sample needs a wave')
      serve({
        waves:
          availability?.map(({ remainingQuota }) => ({
            ...wave,
            remainingQuota,
          })) ?? null,
        documents: documents.slice(0, 1),
      })
      const wrapper = await mountLoaded(LandingAdmissionSection)
      await wrapper.get('[role="checkbox"]').trigger('click')
      expect(wrapper.get('.checklist-count').text()).toBe(
        'Semua berkas wajib siap.',
      )
    },
  )

  it('does not gate registration on deferred or optional documents', async () => {
    serve({ waves: SAMPLE_ADMISSION.waves, documents: documents.slice(2) })
    const wrapper = await mountLoaded(LandingAdmissionSection)
    const count = () => wrapper.get('.checklist-count').text()
    expect(count()).toBe(
      'Tidak ada berkas wajib untuk mendaftar. Silakan mendaftar.',
    )
    const box = wrapper.get('[role="checkbox"]')
    await box.trigger('click')
    expect(box.attributes('aria-checked')).toBe('true')
    expect(count()).toBe(
      'Tidak ada berkas wajib untuk mendaftar. Silakan mendaftar.',
    )
  })

  it('still works when the browser keeps nothing', async () => {
    const blocked = () => {
      throw new Error('blocked')
    }
    vi.stubGlobal('localStorage', { getItem: blocked, setItem: blocked })
    serve({ documents })
    const wrapper = await mountLoaded(LandingAdmissionSection)
    await wrapper.get('[role="checkbox"]').trigger('click')
    expect(wrapper.get('.checklist-count').text()).toBe(
      '1 dari 2 berkas wajib siap',
    )
  })
})

describe('questions', () => {
  const questionsOf = async (props: object) =>
    (await mountLoaded(LandingFaqSection, { ...FAQ, ...props }))
      .findAll('[data-slot="accordion-trigger"]')
      .map((item) => item.text())

  it('stand first, before the answers from the profile', async () => {
    serve(SAMPLE_ADMISSION)
    expect(
      await questionsOf({ serviceHours: '07.00', curriculumName: 'Merdeka' }),
    ).toEqual([
      'Bisakah data diubah?',
      'Jam berapa madrasah bisa dihubungi?',
      'Kurikulum apa yang dipakai?',
    ])
  })

  it('keep the answers from the profile when the server is down', async () => {
    vi.spyOn(landingApi, 'getAdmission').mockRejectedValue(new Error('down'))
    expect(await questionsOf({ serviceHours: '07.00' })).toEqual([
      'Jam berapa madrasah bisa dihubungi?',
    ])
  })

  it('leave only the form when nothing has an answer', async () => {
    serve({})
    const wrapper = await mountLoaded(LandingFaqSection, FAQ)
    expect(wrapper.find('input[type="search"]').exists()).toBe(false)
    expect(wrapper.find('.faq-empty').exists()).toBe(false)
    expect(wrapper.find('textarea').exists()).toBe(true)
    expect(wrapper.text()).not.toContain('disiapkan')
  })

  it('are searched, and say when nothing is found', async () => {
    serve(SAMPLE_ADMISSION)
    const wrapper = await mountLoaded(LandingFaqSection, {
      ...FAQ,
      serviceHours: '07.00',
    })
    await wrapper.get('input[type="search"]').setValue('07.00')
    expect(wrapper.findAll('[data-slot="accordion-item"]')).toHaveLength(1)
    await wrapper.get('input[type="search"]').setValue('tidak ada ini')
    expect(wrapper.get('.faq-empty').text()).toContain('"tidak ada ini"')
  })
})

describe('downloads', () => {
  it('lead to the file of the admission app and name its size', async () => {
    serve(SAMPLE_ADMISSION)
    const wrapper = await mountLoaded(LandingDownloadsSection, {
      downloads: [],
    })
    const link = wrapper.get('.downloads a')
    expect(link.attributes('href')).toBe(
      'https://admission.mts241alikhlash.sch.id/admissions/downloads/d1/file',
    )
    expect(link.text()).toBe('Unduh PDF')
    expect(link.attributes('aria-label')).toBe('Unduh PDF: Brosur PPDB, 100 KB')
    expect(wrapper.get('.download').text()).toContain('Dua halaman.')
    expect(wrapper.classes()).not.toContain('downloads-section--brochure')
  })
})

describe('library', () => {
  it('opens the book that was pressed, also when titles repeat', async () => {
    serveTitles()
    const wrapper = await mountLoaded(LandingLibrarySection)
    const open = () => wrapper.get('.library-open').text()
    expect(open()).toContain('Ani')
    expect(open()).toContain('Bisa dipinjam')
    await wrapper.findAll('.book')[1]?.trigger('click')
    expect(wrapper.findAll('.book[aria-pressed="true"]')).toHaveLength(1)
    expect(open()).toContain('Budi')
    expect(open()).toContain('Rujukan')
    expect(open()).toContain('Sedang dipinjam')
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('shows nothing while loading, a retry after a failure, and books after a successful retry', async () => {
    serveTitles([])
    const empty = await mountLoaded(LandingLibrarySection)
    expect(empty.find('section').exists()).toBe(false)

    vi.spyOn(landingApi, 'getLibraryTitles').mockRejectedValue(new Error('x'))
    const down = mountWithQueries(LandingLibrarySection)
    expect(down.find('section').exists()).toBe(false)
    await flushPromises()
    expect(down.find('section').exists()).toBe(true)
    expect(down.get('.library-section').text()).toContain('Coba lagi')

    serveTitles()
    await down.get('button').trigger('click')
    await flushPromises()
    expect(down.findAll('.book').length).toBeGreaterThan(0)
    expect(down.text()).not.toContain('Coba lagi')
  })

  it.each([
    [SAMPLE_TITLES, true],
    [[], false],
  ])('is named in the guide only with titles', async (titles, isNamed) => {
    serveTitles(titles)
    const wrapper = await mountLoaded(LandingVisitorGuide)
    expect(wrapper.text().includes('Koleksi perpustakaan')).toBe(isNamed)
    expect(wrapper.text()).not.toContain('Mading')
  })
})
