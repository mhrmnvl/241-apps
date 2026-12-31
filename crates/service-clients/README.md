# service-clients

One typed client per service that other services call. A service never builds the address of another service itself.

| Client             | Used by                                                                                              |
| ------------------ | ---------------------------------------------------------------------------------------------------- |
| `AcademicClient`   | admission, assessment, correspondence, counseling, exam, finance, employee, library, portal, student |
| `AdmissionClient`  | finance, portal                                                                                      |
| `AssessmentClient` | exam, student                                                                                        |
| `EmployeeClient`   | academic, assessment, correspondence, counseling, exam, finance, library, portal                     |
| `IdentityClient`   | admission, assessment, correspondence, counseling, exam, finance, employee, portal, student          |
| `LibraryClient`    | portal                                                                                               |
| `PresenceClient`   | assessment, employee                                                                                 |
| `StudentClient`    | academic, admission, assessment, correspondence, counseling, exam, finance, library, portal          |

Names and photos of people come from `service_kit::profiles`, which keeps its own cache.

## Rules

| Rule                                                                      | Value                                                              |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| IDs in one request (`MAX_BATCH_IDS`)                                      | 500; longer lists are split and merged, repeated IDs are sent once |
| Read time limit (`READ_TIMEOUT`)                                          | 3 s                                                                |
| Reads that ask a third service, and single writes (`NESTED_READ_TIMEOUT`) | 10 s                                                               |
| Rollover, enrolment of an applicant, password resets (`BULK_TIMEOUT`)     | 60 s                                                               |
| Reference data in memory (`REFERENCE_TTL`)                                | 60 s, only in methods that end in `_cached`                        |

- Use a `_cached` method to show something. Use the plain method before a write, a permission check or a count that decides something.
- "Not found" is `None`. Every other failure is a 503. Logs hold the path without the search text.
- When the data only decorates a list, the caller logs a warning and shows `-`. When it decides something, the caller fails.

## Tests

`tests/contract_tests.rs` and `tests/school_contract_tests.rs` call every method against a server that answers from the committed contract in `contracts/<service>/openapi.json`. A changed address, field, required input or status value fails there. Add each new method to one of the two lists.
