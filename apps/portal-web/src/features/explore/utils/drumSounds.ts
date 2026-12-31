export interface DrumSound {
  id: string
  label: string
  pitch: number
  seconds: number
  noise: number
}

export const DRUM_SOUNDS: DrumSound[] = [
  { id: 'dum', label: 'Dum', pitch: 90, seconds: 0.45, noise: 0.05 },
  { id: 'tak', label: 'Tak', pitch: 420, seconds: 0.12, noise: 0.5 },
  { id: 'tek', label: 'Tek', pitch: 780, seconds: 0.08, noise: 0.35 },
  { id: 'bass', label: 'Bas', pitch: 58, seconds: 0.7, noise: 0 },
  { id: 'shaker', label: 'Kecrek', pitch: 0, seconds: 0.14, noise: 0.7 },
  { id: 'clap', label: 'Tepuk', pitch: 240, seconds: 0.18, noise: 0.9 },
]

export const DRUM_PATTERN = [
  'bass',
  'tek',
  'tak',
  'dum',
  'shaker',
  'dum',
  'tak',
  'tek',
]

export function playDrum(audio: AudioContext, sound: DrumSound): void {
  const start = audio.currentTime
  const end = start + sound.seconds
  if (sound.pitch > 0) {
    const tone = audio.createOscillator()
    const volume = audio.createGain()
    tone.frequency.setValueAtTime(sound.pitch * 1.6, start)
    tone.frequency.exponentialRampToValueAtTime(sound.pitch, start + 0.05)
    volume.gain.setValueAtTime(0.7, start)
    volume.gain.exponentialRampToValueAtTime(0.001, end)
    tone.connect(volume).connect(audio.destination)
    tone.start(start)
    tone.stop(end)
  }
  if (sound.noise > 0) {
    const length = Math.ceil(audio.sampleRate * sound.seconds)
    const buffer = audio.createBuffer(1, length, audio.sampleRate)
    const samples = buffer.getChannelData(0)
    for (let index = 0; index < length; index += 1) {
      samples[index] = (Math.random() * 2 - 1) * (1 - index / length) ** 3
    }
    const hiss = audio.createBufferSource()
    const volume = audio.createGain()
    hiss.buffer = buffer
    volume.gain.value = sound.noise * 0.5
    hiss.connect(volume).connect(audio.destination)
    hiss.start(start)
  }
}
