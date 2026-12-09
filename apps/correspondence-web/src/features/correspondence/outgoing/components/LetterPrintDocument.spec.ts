// @vitest-environment jsdom
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import LetterPrintDocument from './LetterPrintDocument.vue'

const baseLetterhead = {
  arabicInstitutionName: 'المدرسة الثانوية برساتوان إسلام ٢٤١ الإخلاص',
  institutionTitle: 'MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH',
  addressLines: 'Jl. Madrasah No. 1 Bandung',
  phone: '022-5550101',
  email: 'tu@mts241.sch.id',
  accreditationBar: 'NSM 121232040001 · Terakreditasi A',
  closingMottoArabic: 'اللَّهُ يَأْخُذُ بِأَيْدِيْنَا إِلَى مَا فِيْهِ خَيْرٌ لِلْإِسْلاَمِ وَ الْمُسْلِمِيْن',
}

const baseSigner = {
  name: 'H. Ahmad Fauzi, S.Pd.I.',
  title: 'Kepala Madrasah',
  nip: '197801012005011001',
}

const baseAssets = {
  logoUrl: 'blob:logo',
  stampUrl: 'blob:stamp',
  basmalahUrl: 'blob:basmalah',
  signatureUrl: 'blob:signature',
}

describe('LetterPrintDocument', () => {
  it('renders FORMAL_LETTER with Masehi + Hijri date, sanitized HTML, and Persis motto', () => {
    const wrapper = mount(LetterPrintDocument, {
      props: {
        layoutType: 'FORMAL_LETTER',
        status: 'ISSUED',
        letterNumber: '001/PPI-MTs/SPem/XII/2026',
        letterDate: '2026-11-19',
        hijriDateText: '9 Jumadil Akhir 1448 H',
        city: 'Bandung',
        subject: 'Pemberitahuan Ujian',
        recipientSummary: 'Wali Santri',
        attachmentLabel: '1 berkas',
        showRecipientBlock: true,
        recipientHtml: '<p>Kepada Yth.<br>Wali Santri</p>',
        showBasmalah: true,
        showHijriDate: true,
        showClosingMotto: true,
        bodyHtml:
          '<p>Isi surat resmi.</p><script>alert(1)</script><table><thead><tr><th>No</th></tr></thead><tbody><tr><td>1</td></tr></tbody></table>',
        decreeSections: null,
        hasAppendix: false,
        appendixTitle: null,
        appendixHtml: null,
        useDigitalSignature: false,
        useDigitalStamp: false,
        letterhead: baseLetterhead,
        signer: baseSigner,
        assetUrls: baseAssets,
      },
    })

    expect(wrapper.text()).toContain('001/PPI-MTs/SPem/XII/2026')
    expect(wrapper.text()).toContain('Bandung, 19 November 2026')
    expect(wrapper.text()).toContain('9 Jumadil Akhir 1448 H')
    expect(wrapper.text()).toContain('Pemberitahuan Ujian')
    expect(wrapper.text()).toContain('Wali Santri')
    expect(wrapper.text()).toContain('Isi surat resmi.')
    expect(wrapper.text()).toContain(baseLetterhead.closingMottoArabic)
    expect(wrapper.find('script').exists()).toBe(false)
    expect(wrapper.find('table').exists()).toBe(true)
    expect(
      wrapper.find('[data-testid="digital-signature-image"]').exists(),
    ).toBe(false)
    expect(wrapper.find('[data-testid="digital-stamp-image"]').exists()).toBe(
      false,
    )
  })

  it('renders DECREE with MEMUTUSKAN, Tembusan, and appendix break-before page without repeating letterhead', () => {
    const wrapper = mount(LetterPrintDocument, {
      props: {
        layoutType: 'DECREE',
        status: 'ISSUED',
        letterNumber: '002/PPI-MTs/SKep/XII/2026',
        letterDate: '2026-12-07',
        hijriDateText: '27 Jumadil Akhir 1448 H',
        city: 'Bandung',
        subject: 'Pembentukan Panitia',
        attachmentLabel: '1 berkas',
        showRecipientBlock: false,
        recipientHtml: null,
        showBasmalah: false,
        showHijriDate: true,
        showClosingMotto: false,
        bodyHtml: null,
        decreeSections: {
          headerTitle: 'SURAT KEPUTUSAN KEPALA MADRASAH',
          aboutTitle: 'PEMBENTUKAN PANITIA KEGIATAN',
          considering: ['Bahwa kegiatan perlu panitia.'],
          recalling: ['Undang-Undang Sisdiknas.'],
          noticing: ['Hasil rapat dewan guru.'],
          decisions: [
            {
              ordinal: 'KESATU',
              content: 'Membentuk panitia sebagaimana terlampir.',
            },
          ],
          copies: ['Arsip Tata Usaha', 'Yang bersangkutan'],
        },
        hasAppendix: true,
        appendixTitle: 'SUSUNAN PANITIA',
        appendixHtml:
          '<table><thead><tr><th>No</th><th>Nama</th></tr></thead><tbody><tr><td>1</td><td>Ahmad</td></tr></tbody></table>',
        useDigitalSignature: false,
        useDigitalStamp: false,
        letterhead: baseLetterhead,
        signer: baseSigner,
        assetUrls: baseAssets,
      },
    })

    expect(wrapper.text()).toContain('SURAT KEPUTUSAN KEPALA MADRASAH')
    expect(wrapper.text()).toContain('PEMBENTUKAN PANITIA KEGIATAN')
    expect(wrapper.text()).toContain('MENIMBANG')
    expect(wrapper.text()).toContain('MENGINGAT')
    expect(wrapper.text()).toContain('MEMPERHATIKAN')
    expect(wrapper.text()).toContain('MEMUTUSKAN')
    expect(wrapper.text()).toContain('KESATU')
    expect(wrapper.text()).toContain('Tembusan')
    expect(wrapper.text()).toContain('Arsip Tata Usaha')

    const appendix = wrapper.get('[data-testid="letter-appendix"]')
    expect(appendix.classes()).toContain('letter-appendix')
    expect(appendix.text()).toContain('SUSUNAN PANITIA')
    expect(appendix.find('table').exists()).toBe(true)
    expect(appendix.findAll('[data-testid="letterhead-block"]')).toHaveLength(0)
    expect(wrapper.findAll('[data-testid="letterhead-block"]')).toHaveLength(1)
  })

  it('renders VOID banner when status is VOID', () => {
    const wrapper = mount(LetterPrintDocument, {
      props: {
        layoutType: 'FORMAL_LETTER',
        status: 'VOID',
        letterNumber: '004/PPI-MTs/SPem/XII/2026',
        letterDate: '2026-12-07',
        city: 'Bandung',
        subject: 'Surat Dibatalkan',
        bodyHtml: '<p>Konten</p>',
        letterhead: baseLetterhead,
        signer: baseSigner,
        assetUrls: baseAssets,
      },
    })

    expect(wrapper.find('.letter-void-banner').exists()).toBe(true)
    expect(wrapper.text()).toContain('SURAT DIBATALKAN (VOID)')
  })

  it('renders signature and stamp images only when useDigitalSignature and useDigitalStamp are true', () => {
    const wrapper = mount(LetterPrintDocument, {
      props: {
        layoutType: 'FORMAL_LETTER',
        status: 'ISSUED',
        letterNumber: '003/PPI-MTs/STug/XII/2026',
        letterDate: '2026-12-07',
        hijriDateText: null,
        city: 'Bandung',
        subject: 'Surat Tugas',
        attachmentLabel: '-',
        showRecipientBlock: false,
        recipientHtml: null,
        showBasmalah: false,
        showHijriDate: false,
        showClosingMotto: false,
        bodyHtml: '<p>Menugaskan pegawai.</p>',
        decreeSections: null,
        hasAppendix: false,
        appendixTitle: null,
        appendixHtml: null,
        useDigitalSignature: true,
        useDigitalStamp: true,
        letterhead: baseLetterhead,
        signer: baseSigner,
        assetUrls: baseAssets,
      },
    })

    expect(
      wrapper.get('[data-testid="digital-signature-image"]').attributes('src'),
    ).toBe('blob:signature')
    expect(
      wrapper.get('[data-testid="digital-stamp-image"]').attributes('src'),
    ).toBe('blob:stamp')
  })

  it('uses overflow: visible in @media print and block eslint-disable vue/no-v-html directives', () => {
    const docSource = readFileSync(
      path.resolve(import.meta.dirname, './LetterPrintDocument.vue'),
      'utf8',
    )
    const appendixSource = readFileSync(
      path.resolve(import.meta.dirname, './LetterAppendixBlock.vue'),
      'utf8',
    )
    const cssSource = readFileSync(
      path.resolve(import.meta.dirname, './letter-print.css'),
      'utf8',
    )

    expect(docSource).not.toContain('eslint-disable-next-line')
    expect(docSource).toContain(
      '<!-- eslint-disable vue/no-v-html -- sanitized correspondence HTML -->',
    )
    expect(docSource).toContain('<!-- eslint-enable vue/no-v-html -->')

    expect(appendixSource).not.toContain('eslint-disable-next-line')
    expect(appendixSource).toContain(
      '<!-- eslint-disable vue/no-v-html -- sanitized correspondence HTML -->',
    )
    expect(appendixSource).toContain('<!-- eslint-enable vue/no-v-html -->')

    const printBlock = /@media print\s*\{([\s\S]*)\}\s*$/.exec(cssSource)?.[1]
    expect(printBlock).toBeDefined()
    expect(printBlock).toContain('overflow: visible;')
    expect(printBlock).toContain('break-before: page;')
  })
})
