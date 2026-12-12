import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  AcceptDecisionRequest,
  AcceptManyRequest,
  AcceptManyResponseDto,
  CancelDecisionRequest,
  DecisionMetaDto,
  DecisionOutcomeDto,
  DecisionQueueQuery,
  DecisionRowDto,
  RejectDecisionRequest,
} from '../types'

export async function getDecisionsQueue(query: DecisionQueueQuery = {}) {
  return unwrapPage<DecisionRowDto, DecisionMetaDto>(
    admissionClient.GET('/admissions/decisions', {
      params: { query },
    }),
  )
}

export async function acceptDecision(
  applicationId: string,
  body: AcceptDecisionRequest,
): Promise<DecisionOutcomeDto> {
  return unwrap(
    admissionClient.POST('/admissions/decisions/{applicationId}/accept', {
      params: { path: { applicationId } },
      body,
    }),
  )
}

export async function rejectDecision(
  applicationId: string,
  body: RejectDecisionRequest,
): Promise<DecisionOutcomeDto> {
  return unwrap(
    admissionClient.POST('/admissions/decisions/{applicationId}/reject', {
      params: { path: { applicationId } },
      body,
    }),
  )
}

export async function acceptManyDecisions(
  body: AcceptManyRequest,
): Promise<AcceptManyResponseDto> {
  return unwrap(
    admissionClient.POST('/admissions/decisions/accept-many', { body }),
  )
}

export async function cancelAcceptance(
  applicationId: string,
  body: CancelDecisionRequest,
): Promise<DecisionOutcomeDto> {
  return unwrap(
    admissionClient.POST(
      '/admissions/decisions/{applicationId}/cancel-acceptance',
      {
        params: { path: { applicationId } },
        body,
      },
    ),
  )
}

export async function cancelRejection(
  applicationId: string,
  body: CancelDecisionRequest,
): Promise<DecisionOutcomeDto> {
  return unwrap(
    admissionClient.POST(
      '/admissions/decisions/{applicationId}/cancel-rejection',
      {
        params: { path: { applicationId } },
        body,
      },
    ),
  )
}
