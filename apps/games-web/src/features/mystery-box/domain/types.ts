import { z } from 'zod'
import {
  choiceKeySchema,
  questionItemSchema,
} from '@/features/question-bank/domain/types'

export const TIMER_PRESETS = [0, 15, 30, 60] as const

export const timerPresetSchema = z.union([
  z.literal(0),
  z.literal(15),
  z.literal(30),
  z.literal(60),
])

export type TimerPreset = z.infer<typeof timerPresetSchema>

export const SURPRISE_KINDS = ['BONUS', 'BOMB', 'SWAP'] as const

export const surpriseKindSchema = z.enum(SURPRISE_KINDS)

export type SurpriseKind = z.infer<typeof surpriseKindSchema>

export const teamStateSchema = z.object({
  id: z.string().min(1),
  name: z.string().min(1),
  score: z.number().int().min(0),
  colorIndex: z.number().int().min(0),
})

export type TeamState = z.infer<typeof teamStateSchema>

export const boxStatusSchema = z.enum(['CLOSED', 'RESOLVED'])
export const boxOutcomeSchema = z.enum(['CORRECT', 'WRONG', 'SURPRISE'])

export const questionBoxCellSchema = z.object({
  number: z.number().int().positive(),
  kind: z.literal('QUESTION'),
  question: questionItemSchema,
  status: boxStatusSchema,
  outcome: boxOutcomeSchema.optional(),
})

export const surpriseBoxCellSchema = z.object({
  number: z.number().int().positive(),
  kind: z.literal('SURPRISE'),
  surpriseKind: surpriseKindSchema,
  status: boxStatusSchema,
  outcome: boxOutcomeSchema.optional(),
})

export const boxCellSchema = z.discriminatedUnion('kind', [
  questionBoxCellSchema,
  surpriseBoxCellSchema,
])

export type QuestionBoxCell = z.infer<typeof questionBoxCellSchema>
export type SurpriseBoxCell = z.infer<typeof surpriseBoxCellSchema>
export type BoxCell = z.infer<typeof boxCellSchema>

export const activeModalStateSchema = z
  .discriminatedUnion('kind', [
    z.object({
      kind: z.literal('QUESTION'),
      boxNumber: z.number().int().positive(),
      revealed: z.boolean(),
      selectedChoice: choiceKeySchema.nullable(),
      resolved: z.boolean(),
    }),
    z.object({
      kind: z.literal('SURPRISE'),
      boxNumber: z.number().int().positive(),
    }),
  ])
  .nullable()

export type ActiveModalState = z.infer<typeof activeModalStateSchema>

export const gamePhaseSchema = z.enum(['PLAYING', 'FINISHED'])
export type GamePhase = z.infer<typeof gamePhaseSchema>

export const mysteryBoxConfigSchema = z.object({
  packId: z.string().min(1),
  packTitle: z.string().min(1),
  teams: z.array(z.string().min(1)).min(2).max(4),
  questionLimit: z.number().int().positive().nullable(),
  shuffleBoxes: z.boolean(),
  enableSurprises: z.boolean(),
  basePoints: z.number().int().positive(),
  timerSeconds: timerPresetSchema,
})

export type MysteryBoxConfig = z.infer<typeof mysteryBoxConfigSchema>

export const boxStateSnapshotSchema = z.object({
  number: z.number().int().positive(),
  status: boxStatusSchema,
  outcome: boxOutcomeSchema.optional(),
})

export type BoxStateSnapshot = z.infer<typeof boxStateSnapshotSchema>

export const mysteryBoxSnapshotSchema = z.object({
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  boxStates: z.array(boxStateSnapshotSchema).min(1),
  phase: gamePhaseSchema,
})

export type MysteryBoxSnapshot = z.infer<typeof mysteryBoxSnapshotSchema>

export const mysteryBoxSessionSchema = z.object({
  config: mysteryBoxConfigSchema,
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  boxes: z.array(boxCellSchema).min(1),
  phase: gamePhaseSchema,
  activeModal: activeModalStateSchema,
  undoStack: z.array(mysteryBoxSnapshotSchema),
})

export type MysteryBoxSession = z.infer<typeof mysteryBoxSessionSchema>

export interface TeamRanking {
  team: TeamState
  rank: number
  isTied: boolean
}
