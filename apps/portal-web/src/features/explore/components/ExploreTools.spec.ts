// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { SelectFilter } from '@mts241alikhlash/ui'
import { buttonNamed } from '@/test/buttonNamed'
import { usePassport } from '../composables/usePassport'
import { ref, nextTick } from 'vue'
import { STAMPS } from '../data/stamps'
import { HIDDEN_WORDS } from '../data/words'
import BreathingGuide from './BreathingGuide.vue'
import CapitalQuiz from './CapitalQuiz.vue'
import CardMaker from './CardMaker.vue'
import DailyChallenge from './DailyChallenge.vue'
import DhikrCounter from './DhikrCounter.vue'
import DrawingBoard from './DrawingBoard.vue'
import FocusTimer from './FocusTimer.vue'
import GateColoring from './GateColoring.vue'
import GradeCalculator from './GradeCalculator.vue'
import LetterPuzzle from './LetterPuzzle.vue'
import LightSequence from './LightSequence.vue'
import MathSprint from './MathSprint.vue'
import MazeWalk from './MazeWalk.vue'
import StudyPlanner from './StudyPlanner.vue'
import SavingsPlanner from './SavingsPlanner.vue'
import TaskList from './TaskList.vue'
import TermGlossary from './TermGlossary.vue'
import ThreeInRow from './ThreeInRow.vue'
import TimeCapsule from './TimeCapsule.vue'
import TypingRace from './TypingRace.vue'

beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers()
  vi.setSystemTime(new Date('2026-12-28T03:00:00Z'))
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('passport', () => {
  it('keeps each stamp once and has it again on the next visit', () => {
    const { earn, earned } = usePassport()
    earn('math')
    earn('math')
    expect(earned.value).toEqual(['math'])
    expect(usePassport().earned.value).toEqual(['math'])
  })

  it('ignores unknown saved stamps', () => {
    localStorage.setItem('portal-explorer-stamps', 'math,unknown')
    expect(usePassport().earned.value).toEqual(['math'])
  })

  it('stamps the lanterns only when all five were found', () => {
    localStorage.setItem('portal-lanterns', 'day,journey,works,stories')
    expect(usePassport().earned.value).toEqual([])
    localStorage.setItem('portal-lanterns', 'day,journey,works,stories,closing')
    expect(usePassport().earned.value).toEqual(['lantern'])
  })

  it('waits for available lanterns and retains the earned stamp', async () => {
    localStorage.setItem('portal-lanterns', 'closing')
    const reachable = ref<string[] | null>(null)
    const passport = usePassport(reachable)
    expect(passport.earned.value).toEqual([])
    reachable.value = ['closing']
    await nextTick()
    expect(passport.earned.value).toEqual(['lantern'])
    reachable.value = ['closing', 'works']
    await nextTick()
    expect(usePassport(reachable).earned.value).toEqual(['lantern'])
  })

  it('starts over with no stamps and hidden lanterns', () => {
    localStorage.setItem('portal-lanterns', 'day,journey,works,stories,closing')
    const passport = usePassport()
    STAMPS.forEach(({ id }) => passport.earn(id))
    expect(passport.isFull.value).toBe(true)
    passport.startOver()
    expect(usePassport().earned.value).toEqual([])
  })

  it('still works when the browser refuses storage', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('blocked')
      },
      setItem: () => {
        throw new Error('blocked')
      },
    })
    const { earn, earned } = usePassport()
    earn('math')
    expect(earned.value).toEqual(['math'])
  })
})

describe('study tools', () => {
  it('keeps the weekly plan and stamps it from the third day', async () => {
    const wrapper = mount(StudyPlanner)
    const days = wrapper.findAllComponents(SelectFilter)
    days[0]?.vm.$emit('update:modelValue', 'Matematika')
    days[1]?.vm.$emit('update:modelValue', 'IPA')
    expect(wrapper.emitted('done')).toBeUndefined()
    days[2]?.vm.$emit('update:modelValue', 'Membaca buku')
    expect(wrapper.emitted('done')).toHaveLength(1)
    const writeText = vi.fn().mockResolvedValue(undefined)
    vi.stubGlobal('navigator', { clipboard: { writeText } })
    await buttonNamed(mount(StudyPlanner), 'Salin jadwal').trigger('click')
    expect(writeText).toHaveBeenCalledWith(
      expect.stringMatching(/Matematika\n.*IPA\n.*Membaca buku\n.*-/),
    )
  })

  it('counts focus time down and finishes once', async () => {
    const wrapper = mount(FocusTimer)
    await wrapper.findAll('button')[0]?.trigger('click')
    await wrapper.findAll('button').at(-1)?.trigger('click')
    await vi.advanceTimersByTimeAsync(61_000)
    expect(wrapper.get('[role="timer"]').text()).toBe('08.59')
    await vi.advanceTimersByTimeAsync(20 * 60_000)
    expect(wrapper.emitted('done')).toHaveLength(1)
    expect(wrapper.get('[role="timer"]').text()).toBe('10.00')
  })

  it('tells what the next test needs, also when it cannot be reached', async () => {
    const wrapper = mount(GradeCalculator)
    const scores = wrapper.get('input')
    await scores.setValue('80, 75, 90')
    expect(wrapper.text()).toContain('Rata-rata 81,7')
    expect(wrapper.text()).toContain('paling sedikit 95')
    await scores.setValue('50 50 50')
    expect(wrapper.text()).toContain('Belum terkejar')
    await scores.setValue('abc')
    expect(wrapper.text()).toContain('Tulis nilainya')
  })
})

describe('games', () => {
  it('ends the sums after thirty seconds and stops the clock when it leaves', async () => {
    const wrapper = mount(MathSprint)
    await wrapper.get('button').trigger('click')
    await vi.advanceTimersByTimeAsync(29_000)
    expect(wrapper.emitted('done')).toBeUndefined()
    await vi.advanceTimersByTimeAsync(1000)
    expect(wrapper.emitted('done')).toHaveLength(1)
    await wrapper.get('button').trigger('click')
    wrapper.unmount()
    expect(vi.getTimerCount()).toBe(0)
  })

  it('locks a solved word, so it counts once', async () => {
    const wrapper = mount(LetterPuzzle)
    const word = HIDDEN_WORDS[0]?.word ?? ''
    const tiles = wrapper
      .findAll('button')
      .filter((button) => button.text().length === 1)
    const taken = new Set<number>()
    for (const letter of word) {
      const place = tiles.findIndex(
        (tile, index) => tile.text() === letter && !taken.has(index),
      )
      taken.add(place)
      await tiles[place]?.trigger('click')
    }
    expect(wrapper.text()).toContain('Tepat!')
    const erase = wrapper
      .findAll('button')
      .find((button) => button.text() === 'Hapus huruf')
    expect(erase?.attributes('disabled')).toBeDefined()
  })

  it('answers each move in three in a row and refuses a taken place', async () => {
    const wrapper = mount(ThreeInRow)
    const places = () => wrapper.findAll('.row-place')
    await places()[0]?.trigger('click')
    expect(wrapper.findAll('.row-place--player')).toHaveLength(1)
    expect(wrapper.findAll('.row-place--computer')).toHaveLength(1)
    await places()[0]?.trigger('click')
    await places()[4]?.trigger('click')
    expect(wrapper.findAll('.row-place--player')).toHaveLength(1)
  })
})

describe('more daily tools', () => {
  it('counts the weeks of saving and says when it is enough', async () => {
    const wrapper = mount(SavingsPlanner)
    const [goal, saved] = wrapper.findAll('input')
    expect(wrapper.text()).toContain('17 pekan lagi')
    expect(wrapper.text()).toContain('26 April 2027')
    await saved?.setValue('250000')
    expect(wrapper.text()).toContain('Sudah cukup!')
    await goal?.setValue('')
    expect(wrapper.text()).toContain('Sudah cukup!')
  })

  it('changes the phrase every 33 taps and stops after 99', async () => {
    const wrapper = mount(DhikrCounter)
    const circle = wrapper.get('.dhikr')
    const tap = async (times: number) => {
      for (let turn = 0; turn < times; turn += 1) await circle.trigger('click')
    }
    await tap(33)
    expect(circle.text()).toContain('Alhamdulillah')
    await tap(65)
    expect(wrapper.emitted('done')).toBeUndefined()
    await tap(10)
    expect(wrapper.emitted('done')).toHaveLength(1)
    expect(wrapper.get('.dhikr-count').text()).toBe('33')
  })

  it('leads three rounds of breathing', async () => {
    const wrapper = mount(BreathingGuide)
    await wrapper.get('button').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toBe('Tarik napas')
    await vi.advanceTimersByTimeAsync(8000)
    expect(wrapper.get('[role="status"]').text()).toBe('Embuskan')
    await vi.advanceTimersByTimeAsync(34_000)
    expect(wrapper.emitted('done')).toHaveLength(1)
    expect(vi.getTimerCount()).toBe(0)
  })

  it('searches the glossary in terms and meanings', async () => {
    const wrapper = mount(TermGlossary)
    await wrapper.get('input').setValue('  MENGULANG ')
    expect(wrapper.findAll('dt').map((term) => term.text())).toEqual([
      'Murajaah',
    ])
    await wrapper.get('input').setValue('zzz')
    expect(wrapper.get('[role="status"]').text()).toContain('Belum ada')
  })
})

describe('task list', () => {
  it('adds, checks, removes and remembers tasks', async () => {
    const wrapper = mount(TaskList)
    const add = async (text: string) => {
      await wrapper.get('input').setValue(text)
      await wrapper.get('form').trigger('submit')
    }
    await add('Fikih, hal. 12')
    await add('   ')
    await add('Baca buku')
    expect(wrapper.findAll('li')).toHaveLength(2)
    await wrapper.get('[role="checkbox"]').trigger('click')
    expect(wrapper.emitted('done')).toBeUndefined()
    const again = mount(TaskList)
    expect(again.findAll('li').map((item) => item.text())).toEqual([
      'Fikih, hal. 12',
      'Baca buku',
    ])
    expect(again.findAll('.task--done')).toHaveLength(1)
    await wrapper.get('[aria-label="Hapus Baca buku"]').trigger('click')
    expect(mount(TaskList).findAll('li')).toHaveLength(1)
  })

  it('takes no more than twelve tasks', async () => {
    const wrapper = mount(TaskList)
    for (let turn = 0; turn < 14; turn += 1) {
      await wrapper.get('input').setValue(`Tugas ${turn}`)
      await wrapper.get('form').trigger('submit')
    }
    expect(wrapper.findAll('li')).toHaveLength(12)
  })
})

describe('daily challenge', () => {
  it('stamps the third day in a row and can be taken back', async () => {
    localStorage.setItem('portal-challenge-days', '2026-12-26,2026-12-27')
    const wrapper = mount(DailyChallenge)
    expect(wrapper.get('[role="status"]').text()).toBe('2 hari berturut-turut.')
    await wrapper.get('button').trigger('click')
    expect(wrapper.emitted('done')).toHaveLength(1)
    expect(wrapper.findAll('.challenge-day--done')).toHaveLength(3)
    await wrapper.get('button').trigger('click')
    expect(localStorage.getItem('portal-challenge-days')).toBe(
      '2026-12-26,2026-12-27',
    )
  })
})

describe('letter to later', () => {
  it('hides the letter until its day and shows it from then on', async () => {
    const wrapper = mount(TimeCapsule)
    expect(
      buttonNamed(wrapper, 'Segel suratnya').attributes('disabled'),
    ).toBeDefined()
    await wrapper.get('textarea').setValue('Halo, aku nanti.\nSemangat!')
    await wrapper.get('form').trigger('submit')
    expect(wrapper.text()).toContain('Tersegel sampai 28 Juni 2027')
    expect(wrapper.text()).not.toContain('Halo')
    vi.setSystemTime(new Date('2027-06-27T03:00:00Z'))
    expect(mount(TimeCapsule).text()).not.toContain('Halo')
    vi.setSystemTime(new Date('2027-06-28T03:00:00Z'))
    expect(mount(TimeCapsule).get('.capsule-letter').text()).toBe(
      'Halo, aku nanti.\nSemangat!',
    )
  })

  it('asks once more before it throws the letter away', async () => {
    localStorage.setItem('portal-letter', '2027-06-28,Halo')
    const wrapper = mount(TimeCapsule)
    await wrapper.get('button').trigger('click')
    expect(localStorage.getItem('portal-letter')).toBe('2027-06-28,Halo')
    expect(wrapper.get('button').text()).toBe('Ya, buang suratnya')
    await wrapper.get('button').trigger('click')
    expect(localStorage.getItem('portal-letter')).toBe('')
    expect(wrapper.find('textarea').exists()).toBe(true)
  })
})

describe('more games', () => {
  it('walks the maze with keys and buttons, not through a wall', async () => {
    vi.spyOn(Math, 'random').mockReturnValue(0)
    const wrapper = mount(MazeWalk)
    const spot = () => wrapper.get('.maze').attributes('aria-label')
    expect(spot()).toContain('kolom 1 baris 1')
    await wrapper.trigger('keydown', { key: 'ArrowUp' })
    await wrapper.trigger('keydown', { key: 'a' })
    expect(spot()).toContain('kolom 1 baris 1')
    await wrapper.trigger('keydown', { key: 'ArrowRight' })
    expect(spot()).toContain('kolom 2 baris 1')
    await wrapper.get('[aria-label="Ke kiri"]').trigger('click')
    expect(spot()).toContain('kolom 1 baris 1')
    vi.restoreAllMocks()
  })

  it('measures the typing from the first letter to the last', async () => {
    const wrapper = mount(TypingRace)
    const sentence = wrapper.get('.typing-sentence').text()
    const input = wrapper.get('input')
    await input.setValue(sentence.slice(0, 1))
    await vi.advanceTimersByTimeAsync(12_000)
    await input.setValue(sentence)
    expect(sentence).toHaveLength(48)
    expect(wrapper.get('[role="status"]').text()).toBe(
      '48 kata per menit, 100% tepat.',
    )
    expect(wrapper.emitted('done')).toHaveLength(1)
  })

  it('counts one answer per province and shows the right city', async () => {
    vi.spyOn(Math, 'random').mockReturnValue(0)
    const wrapper = mount(CapitalQuiz)
    const cities = wrapper.findAll('.landing-option')
    const right = cities.find((city) => city.text() === 'Banda Aceh')
    const wrong = cities.find((city) => city.text() !== 'Banda Aceh')
    await wrong?.trigger('click')
    await right?.trigger('click')
    expect(wrapper.text()).toContain('Jawabannya Banda Aceh.')
    expect(wrapper.text()).toContain('Benar beruntun: 0')
    vi.restoreAllMocks()
  })

  it('grows the light sequence and ends at a wrong lamp', async () => {
    vi.spyOn(Math, 'random').mockReturnValue(0.3)
    const wrapper = mount(LightSequence)
    await wrapper.findAll('button').at(-1)?.trigger('click')
    const lamps = wrapper.findAll('.lamp')
    await lamps[1]?.trigger('click')
    expect(wrapper.text()).toContain('Perhatikan')
    await vi.advanceTimersByTimeAsync(3000)
    expect(wrapper.text()).toContain('Giliranmu')
    await lamps[1]?.trigger('click')
    await vi.advanceTimersByTimeAsync(4000)
    await lamps[1]?.trigger('click')
    await lamps[0]?.trigger('click')
    expect(wrapper.text()).toContain('Keliru di urutan 2. Terpanjang 1.')
    vi.restoreAllMocks()
  })
})

describe('making things', () => {
  it('draws a line and takes it back', async () => {
    const wrapper = mount(DrawingBoard)
    const board = wrapper.get('.board-paper')
    Object.assign(board.element, { setPointerCapture: () => undefined })
    await board.trigger('pointerdown', { pointerId: 1 })
    await board.trigger('pointermove')
    await board.trigger('pointerup')
    const line = wrapper.get('path[stroke]').attributes('d')
    await board.trigger('pointermove')
    expect(wrapper.findAll('path[stroke]')).toHaveLength(1)
    expect(wrapper.get('path[stroke]').attributes('d')).toBe(line)
    const undo = wrapper
      .findAll('button')
      .find((button) => button.text() === 'Urungkan')
    await undo?.trigger('click')
    expect(wrapper.findAll('path[stroke]')).toHaveLength(0)
    expect(undo?.attributes('disabled')).toBeDefined()
  })

  it('asks for a name before it saves a card', async () => {
    const wrapper = mount(CardMaker, { props: { hasBadge: false } })
    await wrapper.get('form').trigger('submit')
    expect(wrapper.text()).toContain('Tulis dulu namamu.')
    expect(wrapper.emitted('done')).toBeUndefined()
  })

  it('paints a part of the gate and clears it again', async () => {
    const wrapper = mount(GateColoring)
    const part = wrapper.get('[aria-label$="belum diwarnai"]')
    const name = part.attributes('aria-label')
    await part.trigger('click')
    expect(part.attributes('aria-label')).not.toBe(name)
    await wrapper.findAll('button').at(-1)?.trigger('click')
    expect(part.attributes('aria-label')).toBe(name)
  })
})
