import {
  CalendarDays,
  FileStack,
  FileText,
  Images,
  ListChecks,
  Megaphone,
  Menu,
  MessageCircleHeart,
  MessageSquareQuote,
  Newspaper,
  Palette,
  School,
  Settings,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const portalMenuSections: MenuSection[] = [
  {
    key: 'content',
    label: 'Konten',
    items: [
      {
        key: 'news',
        title: 'Berita',
        url: '/admin/news',
        icon: Newspaper,
        requiredPermission: 'portal-posts.read',
      },
      {
        key: 'articles',
        title: 'Artikel',
        url: '/admin/articles',
        icon: FileText,
        requiredPermission: 'portal-posts.read',
      },
      {
        key: 'announcements',
        title: 'Pengumuman',
        url: '/admin/announcements',
        icon: Megaphone,
        requiredPermission: 'portal-posts.read',
      },
      {
        key: 'agenda',
        title: 'Agenda',
        url: '/admin/agenda',
        icon: CalendarDays,
        requiredPermission: 'portal-agendas.read',
      },
      {
        key: 'gallery',
        title: 'Galeri',
        url: '/admin/gallery',
        icon: Images,
        requiredPermission: 'portal-albums.read',
      },
      {
        key: 'stories',
        title: 'Cerita Warga',
        url: '/admin/stories',
        icon: MessageSquareQuote,
        requiredPermission: 'portal-stories.read',
      },
      {
        key: 'works',
        title: 'Mading Siswa',
        url: '/admin/works',
        icon: Palette,
        requiredPermission: 'portal-works.read',
      },
      {
        key: 'employee-messages',
        title: 'Pesan Guru',
        url: '/admin/employee-messages',
        icon: MessageCircleHeart,
        requiredPermission: 'portal-employee-messages.read',
      },
    ],
  },
  {
    key: 'portal-settings',
    label: 'Pengaturan Portal',
    items: [
      {
        key: 'school-profile',
        title: 'Profil Madrasah',
        url: '/admin/profile',
        icon: School,
        requiredPermission: 'portal-settings.read',
      },
      {
        key: 'home',
        title: 'Beranda',
        url: '/admin/home',
        icon: Settings,
        requiredPermission: 'portal-settings.read',
      },
      {
        key: 'pages',
        title: 'Halaman',
        url: '/admin/pages',
        icon: FileStack,
        requiredPermission: 'portal-pages.read',
      },
      {
        key: 'navigation',
        title: 'Menu Portal',
        url: '/admin/menu',
        icon: Menu,
        requiredPermission: 'portal-pages.read',
      },
      {
        key: 'settings-reference-data',
        title: 'Taksonomi',
        url: '#',
        icon: ListChecks,
        requiredAnyPermission: ['portal-categories.read', 'portal-tags.read'],
        items: [
          {
            key: 'categories',
            title: 'Kategori',
            url: '/admin/categories',
            requiredPermission: 'portal-categories.read',
          },
          {
            key: 'tags',
            title: 'Tag',
            url: '/admin/tags',
            requiredPermission: 'portal-tags.read',
          },
        ],
      },
    ],
  },
]

export const menuSections = portalMenuSections
