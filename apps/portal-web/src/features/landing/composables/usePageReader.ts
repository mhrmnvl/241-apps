import { inject, provide, type InjectionKey } from 'vue'
import { useSpeech } from '@/shared/composables/useSpeech'

type Speech = ReturnType<typeof useSpeech>

const PAGE_SPEECH_KEY: InjectionKey<Speech> = Symbol('page-speech')

export function providePageReader() {
  provide(PAGE_SPEECH_KEY, useSpeech())
}

export function usePageReader() {
  const { languages, isSpeaking, speak, stop } = inject(
    PAGE_SPEECH_KEY,
    useSpeech,
    true,
  )

  function readPart() {
    const middle = window.innerHeight / 2
    const part = [
      ...document.querySelectorAll<HTMLElement>(
        '#main-content section, #main-content article',
      ),
    ].find((element) => {
      const { top, bottom } = element.getBoundingClientRect()
      return top <= middle && middle <= bottom
    })
    const text = (part ?? document.getElementById('main-content'))?.innerText
    if (text) speak(text, 'id-ID')
  }

  return { isSpeaking, languages, readPart, stop }
}
