import { normalizeWhatsAppPhone } from '@mts241alikhlash/web-shared/utils/whatsapp'

export interface SchoolQuestion {
  name: string
  topic: string
  message: string
}

export function questionText({ name, topic, message }: SchoolQuestion): string {
  const sender = name.trim() ? `Saya ${name.trim()}, ingin` : 'Saya ingin'
  return `Assalamu'alaikum. ${sender} bertanya tentang ${topic}.\n\n${message.trim()}`
}

export function whatsAppQuestionUrl(
  phone: string | null | undefined,
  question: SchoolQuestion,
): string | null {
  const number = normalizeWhatsAppPhone(phone)
  if (!number.startsWith('628')) return null
  return `https://wa.me/${number}?text=${encodeURIComponent(questionText(question))}`
}

export function emailQuestionUrl(
  email: string | null | undefined,
  question: SchoolQuestion,
): string | null {
  if (!email || !/^[^\s@?&]+@[^\s@?&]+$/.test(email)) return null
  const subject = encodeURIComponent(`Pertanyaan tentang ${question.topic}`)
  return `mailto:${email}?subject=${subject}&body=${encodeURIComponent(questionText(question))}`
}

export function questionChannels(
  phone: string | null | undefined,
  email: string | null | undefined,
  question: SchoolQuestion,
) {
  return [
    {
      label: 'Kirim lewat WhatsApp',
      href: whatsAppQuestionUrl(phone, question),
    },
    { label: 'Kirim lewat email', href: emailQuestionUrl(email, question) },
  ].filter((channel) => channel.href !== null)
}
