import { onBeforeUnmount, onMounted, ref } from 'vue'

export function useSpeech() {
  const languages = ref<string[]>([])
  const isSpeaking = ref(false)
  const engine = typeof speechSynthesis === 'undefined' ? null : speechSynthesis

  function readVoices() {
    languages.value =
      engine?.getVoices().map(({ lang }) => lang.slice(0, 2)) ?? []
  }

  function stop() {
    engine?.cancel()
    isSpeaking.value = false
  }

  function speak(text: string, language: string) {
    if (!engine) return
    stop()
    const speech = new SpeechSynthesisUtterance(text)
    speech.lang = language
    speech.rate = 0.9
    speech.onend = () => {
      isSpeaking.value = false
    }
    speech.onerror = speech.onend
    isSpeaking.value = true
    engine.speak(speech)
  }

  onMounted(() => {
    readVoices()
    engine?.addEventListener('voiceschanged', readVoices)
  })

  onBeforeUnmount(() => {
    engine?.removeEventListener('voiceschanged', readVoices)
    stop()
  })

  return { languages, isSpeaking, speak, stop }
}
