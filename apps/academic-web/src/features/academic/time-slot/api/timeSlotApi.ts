import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateTimeSlotTypePayload,
  SaveTimeSlotPayload,
  TimeSlot,
  TimeSlotType,
  UpdateTimeSlotTypePayload,
} from '../types'

export const timeSlotApi = {
  list: async (): Promise<TimeSlot[]> => {
    const page = await unwrapPage<TimeSlot>(academicClient.GET('/time-slots'))
    return page.data
  },

  listTypes: (): Promise<TimeSlotType[]> =>
    unwrap<TimeSlotType[]>(academicClient.GET('/time-slots/types')),

  save: (slots: SaveTimeSlotPayload[]): Promise<TimeSlot[]> =>
    unwrap<TimeSlot[]>(academicClient.PUT('/time-slots', { body: { slots } })),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/time-slots/{id}', {
        params: { path: { id } },
      }),
    ),

  createType: (body: CreateTimeSlotTypePayload): Promise<TimeSlotType> =>
    unwrap<TimeSlotType>(academicClient.POST('/time-slots/types', { body })),

  updateType: (
    id: string,
    body: UpdateTimeSlotTypePayload,
  ): Promise<TimeSlotType> =>
    unwrap<TimeSlotType>(
      academicClient.PATCH('/time-slots/types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  removeType: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/time-slots/types/{id}', {
        params: { path: { id } },
      }),
    ),
}
