import type { RouteRecordRaw } from 'vue-router'

export const documentReviewRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/document-reviews',
    name: 'admin-document-reviews',
    component: () => import('./views/DocumentReviewListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-documents.read',
      title: 'Verifikasi Berkas',
      description: 'Periksa berkas yang diunggah pendaftar.',
      breadcrumbs: [{ title: 'Verifikasi Berkas' }],
    },
  },
  {
    path: '/admin/document-reviews/:applicationId',
    name: 'admin-document-review',
    component: () => import('./views/DocumentReviewView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-documents.read',
      title: 'Periksa Berkas',
      description: 'Setujui atau tolak berkas pendaftar, lalu kirim hasilnya.',
      breadcrumbs: [
        { title: 'Verifikasi Berkas', href: '/admin/document-reviews' },
        { title: 'Periksa' },
      ],
    },
  },
]
