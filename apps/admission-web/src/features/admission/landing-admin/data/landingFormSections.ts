import { isLandingRecord } from '../domain/landingFormTree'
import type { LandingRecord } from '../types'
import {
  CORE_LANDING_SECTIONS,
  imageField,
  textField,
} from './landingFormConfig'
import type { LandingSectionConfig } from './landingFormConfig'

function isSampleStory(item: LandingRecord, defaults: LandingRecord): boolean {
  const samples = Array.isArray(defaults.items) ? defaults.items : []
  return samples.some(
    (sample) =>
      isLandingRecord(sample) &&
      sample.placeholder === true &&
      (sample.name === item.name || sample.quote === item.quote),
  )
}

const EXTRA_LANDING_SECTIONS: LandingSectionConfig[] = [
  {
    key: 'steps',
    label: 'Alur pendaftaran',
    hint: 'Tiga sampai lima langkah. Desain menyesuaikan jumlah kolomnya.',
    fields: [
      textField('title', 'Judul', 80),
      textField('description', 'Deskripsi', 300, { multiline: true }),
      {
        kind: 'list',
        name: 'items',
        label: 'Langkah',
        itemLabel: 'Langkah',
        itemNoun: 'langkah',
        min: 3,
        max: 5,
        titleField: 'title',
        fields: [
          textField('title', 'Judul langkah', 60),
          textField('description', 'Penjelasan', 200, { multiline: true }),
        ],
        blank: () => ({ title: '', description: '' }),
      },
    ],
  },
  {
    key: 'faq',
    label: 'Tanya jawab',
    hint: 'Pertanyaan yang sering diajukan calon siswa dan orang tua.',
    fields: [
      textField('title', 'Judul', 80),
      textField('description', 'Deskripsi', 200, { multiline: true }),
      {
        kind: 'list',
        name: 'items',
        label: 'Pertanyaan',
        itemLabel: 'Pertanyaan',
        itemNoun: 'pertanyaan',
        min: 1,
        max: 15,
        titleField: 'question',
        fields: [
          textField('question', 'Pertanyaan', 150),
          textField('answer', 'Jawaban', 600, { multiline: true }),
        ],
        blank: () => ({ question: '', answer: '' }),
      },
    ],
  },
  {
    key: 'stories',
    label: 'Cerita keluarga',
    hint: 'Kisah alumni dan orang tua. Kosongkan daftar untuk menyembunyikan bagian ini.',
    fields: [
      textField('label', 'Teks kecil di atas judul', 80),
      textField('title', 'Judul', 80),
      textField('description', 'Deskripsi', 250, { multiline: true }),
      {
        kind: 'list',
        name: 'items',
        label: 'Cerita',
        itemLabel: 'Cerita',
        itemNoun: 'cerita',
        min: 0,
        max: 8,
        titleField: 'name',
        fields: [
          textField('kind', 'Jenis cerita', 40),
          textField('quote', 'Kutipan', 500, { multiline: true }),
          textField('name', 'Nama', 60),
          textField('position', 'Jabatan atau pekerjaan (opsional)', 80, {
            optional: true,
          }),
          { kind: 'tags', name: 'tags', label: 'Label', maxItems: 3, max: 60 },
          imageField('photo', 'Foto (opsional)', 'photo', { optional: true }),
        ],
        itemCheck: (item, defaults) =>
          isSampleStory(item, defaults)
            ? {
                path: 'name',
                message:
                  'Ini masih cerita contoh. Ganti dengan cerita nyata atau hapus.',
              }
            : null,
        blank: () => ({
          kind: '',
          quote: '',
          name: '',
          position: '',
          tags: [],
          photo: null,
        }),
      },
    ],
  },
  {
    key: 'closing',
    label: 'Penutup',
    hint: 'Ajakan terakhir di bagian bawah halaman.',
    fields: [
      textField('title', 'Judul', 100),
      textField('description', 'Deskripsi', 250, { multiline: true }),
      textField('registerLabel', 'Tombol pendaftaran', 40),
      textField('requirementsLabel', 'Tautan persyaratan', 60),
      {
        kind: 'group',
        name: 'photo',
        label: 'Foto',
        fields: [
          imageField('image', 'Foto', 'photo', {
            builtIn: '/hero/rapat-orangtua.webp',
          }),
          textField('alt', 'Deskripsi foto (untuk pembaca layar)', 200),
        ],
      },
    ],
  },
]

export const LANDING_SECTIONS: LandingSectionConfig[] = [
  ...CORE_LANDING_SECTIONS,
  ...EXTRA_LANDING_SECTIONS,
]
