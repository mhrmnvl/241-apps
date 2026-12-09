# Glossary

Indonesian domain terms for MTs Persis 241 Al-Ikhlash Rust services, the English identifier in code/APIs, and meaning.

## Library (`library-service`)

- **Kategori Buku** — `BookCategory` (`book_categories`) — Dewey Decimal Classification (DDC) or madrasah book classification group.
- **Judul Buku** — `BookTitle` (`book_titles`) — bibliographic title record (title, author, publisher, year, optional ISBN, DDC code, shelf location).
- **Eksemplar** — `BookCopy` (`book_copies`) — one physical copy of a title, identified by unique `copyCode` (barcode/inventory number), with `condition` (`GOOD`, `DAMAGED`, `LOST`) and `status` (`AVAILABLE`, `BORROWED`, `MAINTENANCE`, `RETIRED`).
- **Sumber Perolehan** — `AcquisitionSource` — how a copy was acquired (`BOS`, `GRANT`, `PURCHASE`, `OTHER`).
- **Aturan Perpustakaan** — `LibraryPolicy` (`library_policies`) — borrowing limits, duration, renewal caps, and daily fine in integer Rupiah per `BorrowerType` (`STUDENT` or `EMPLOYEE`).
- **Peminjaman** — `BookLoan` (`book_loans`) — circulation record for one physical copy lent to a `borrowerUserId` (`ACTIVE`, `RETURNED`, `LOST`). Overdue is derived from `status == ACTIVE && dueDate < todayJakarta`.
- **Denda** — `LoanFine` (`loan_fines`) — monetary fine in integer Rupiah for `OVERDUE`, `DAMAGED_BOOK`, or `LOST_BOOK`, with status `UNPAID`, `PAID`, or `WAIVED`.
- **Bebas Pustaka** — `ClearanceStatus` (`CLEAR` / `BLOCKED`) — confirmation that a borrower has zero active loans and zero unpaid fines.
- **Pustakawan** — `LIBRARIAN` — staff role managing library catalog, circulation, fines, policies, and clearance.

## Counseling (`counseling-service`)

- **Kode Etik Santri** — `EthicsRule` (`ethics_rules`) — madrasah code of conduct clause with `severity` (`LIGHT`, `MODERATE`, `SEVERE`), optional integer `points`, and `defaultSanction`.
- **Pelanggaran & Kesiangan** — `StudentIncident` (`student_incidents`) — recorded `VIOLATION` or morning `TARDINESS` entry (`OPEN`, `FOLLOW_UP`, `RESOLVED`) with optional evidence files (`IncidentEvidence` / `incident_evidences`).
- **Kasus Konseling** — `CounselingCase` (`counseling_cases`) — student guidance case (`BK-YYYY-NNNN`) with `category`, `source`, non-sensitive `summary`, and `status` (`OPEN`, `IN_PROGRESS`, `MONITORING`, `RESOLVED`, `CLOSED`).
- **Sesi Konseling** — `CounselingSession` (`counseling_sessions`) — confidential BK session record (`confidentialNotes`, `assessment`, `actionPlan`) gated strictly by `counseling-sessions.read-sensitive` and `counseling-sessions.manage`.
- **Surat Internal** — `CounselingLetter` (`counseling_letters`) — internal BK/Kesantrian correspondence (`PARENT_SUMMONS` / PO, `WARNING_LETTER` / SP 1–3, `STATEMENT_LETTER` / PS, `DISPENSATION` / SDIS, `ATTENDANCE_NOTICE` / SPEM) with calendar-year numbering, snapshots, multi-subject dispensations (`counseling_letter_subjects`), and wet-ink scan archiving (`SIGNED_ARCHIVED`).
- **Penandatangan & Kop Surat** — `LetterSigner` (`counseling_signers`) & `LetterSettings` (`counseling_letter_settings`) — authorized signatory (`PRINCIPAL`, `STUDENT_AFFAIRS`, `COUNSELOR`, `OTHER`) and madrasah letterhead/numbering settings.
- **Izin Keluar-Masuk** — `StudentGatePass` (`student_gate_passes`) — daily student gate pass (`IZ-YYYY-NNNN`) for temporary exit (`EXIT_RETURN`) or early leave (`EXIT_EARLY`) with status `OUT`, `RETURNED`, `COMPLETED`, or `CANCELLED`.
- **Kegiatan Kesantrian** — `StudentActivity` (`student_activities`) — student-affairs activity archive (`LDKS`, `MABIT`, `MATSAMA`, `TAHFIDZ`, `COMPETITION`, `SOCIAL`, `OTHER`) with categorized documents (`ActivityDocument` / `activity_documents`) and linked dispensation letters.
- **Profil Pembinaan Santri** — `StudentGuidanceProfile` — 360° student guidance overview aggregating incidents, points, active `WARNING_LETTER` level in the active academic year, warning history, letters (including multi-student dispensations), gate passes, and non-sensitive case summaries (`sessionCount` only).
- **Guru BK & Kesantrian** — `COUNSELOR`, `STUDENT_AFFAIRS_STAFF`, `VICE_PRINCIPAL_STUDENT_AFFAIRS` — madrasah guidance and student-affairs roles managing counseling, discipline, internal letters, gate passes, and activities.

## Correspondence (`correspondence-service`)

- **Kop Surat** — `CorrespondenceSetting` (`correspondence_settings`) — singleton (`key = 'default'`) madrasah letterhead configuration, institution code, Arabic header/closing motto, default numbering pattern, and image asset slots (`logo`, `stamp`, `basmalah`).
- **Penandatangan** — `CorrespondenceSigner` (`correspondence_signers`) — authorized correspondence signatory (`name`, `title`, optional `nip`, digital signature image) with at most one active default signer.
- **Kategori Surat** — `LetterCategory` (`letter_categories`) & `letter_sequence_counters` — letter classification with unique active `code` (e.g., `SKep`, `SPem`, `SUnd`), `defaultLayout` (`FORMAL_LETTER` or `DECREE`), optional numbering pattern override, and per-year sequence counter.
- **Template Surat** — `LetterTemplate` (`letter_templates`) — reusable correspondence blueprint tied to a category, specifying `layoutType`, `entitySource` (`NONE`, `STUDENT`, `EMPLOYEE`, `EMPLOYEES_MULTI`), sanitized HTML body, optional `decreeSections`, and optional appendix.
- **Surat Keluar** — `OutgoingLetter` (`outgoing_letters`) — official outgoing correspondence (`COMPOSED`, `EXTERNAL_UPLOAD`, `RESERVED_ONLY`) moving through `DRAFT`, `RESERVED`, `ISSUED`, and `VOID`, freezing immutable `letterheadSnapshot` and `signerSnapshot` at issuance and supporting signed archive scans.
- **Surat Keputusan / SK** — `LetterLayoutType::Decree` & `DecreeSections` — formal decision letter layout structured into `headerTitle`, `aboutTitle`, `considering` (Menimbang), `recalling` (Mengingat), `noticing` (Memperhatikan), `decisions` (Memutuskan), and `copies` (Tembusan).
- **Reservasi Nomor** — `OutgoingLetterStatus::Reserved` (`POST /correspondence/outgoing-letters/reserve`) — pre-allocated official letter sequence and formatted `letterNumber` without issuing the final document yet.
- **Surat Masuk** — `IncomingLetter` (`incoming_letters`) — logged external correspondence with sender, origin letter number, `urgency` (`NORMAL`, `IMPORTANT`, `URGENT`), summary, and optional scanned PDF/image file.
- **Agenda Masuk** — `incoming_agenda_counters` (`agendaYear`, `agendaNumber`) — sequential per-year incoming mail registry number allocated atomically in PostgreSQL.
- **Disposisi** — `DispositionDto` / `MyDisposition` (`letter_dispositions`) — staff follow-up assignment on an incoming letter (`PENDING`, `IN_PROGRESS`, `DONE`) with assignee snapshot, instruction, due date, completion note, and self-service `/correspondence/me/dispositions` routes.

## HR & Payroll (`hr-service`)

- **Jenis Kepegawaian** — `EmploymentTypeDto` (`employment_types`) — madrasah employment status classification (`PNS`, `PPPK`, `GTY`, `GTT`, `PTY`, `PTT`).
- **Kategori Jabatan** — `PositionCategoryDto` (`position_categories`) — organizational grouping for staff roles (`LEADERSHIP` / Pimpinan, `EDUCATOR` / Pendidik, `EDUCATION_STAFF` / Tenaga Kependidikan).
- **Jabatan** — `PositionDto` (`positions`) — madrasah structural or functional role belonging to a `PositionCategory` (e.g., Kepala Madrasah, Guru, Bendahara, Operator).
- **Pegawai** — `EmployeeDto` (`employees`) — madrasah staff record linked by `userId` to identity profiles, carrying optional unique `nip` (Nomor Induk Pegawai) and `nuptk` (Nomor Unik Pendidik dan Tenaga Kependidikan), `employmentType`, and assigned positions.
- **Penugasan Jabatan** — `EmployeePositionDto` (`employee_positions`) — assignment of a `Position` to an `Employee` with `hireDate` and at most one active `isPrimary` position per employee.
- **Impor Massal Pegawai** — `BulkImportEmployeesResponseDto` & `ResolveBulkImportConflictsDto` — two-phase `.xlsx` employee import (`POST /employees/bulk-import` read-only preview + conflict detection, followed by `POST /employees/bulk-import/resolve` for skip/update resolution).
- **Komponen Gaji** — `SalaryComponentDto` (`salary_components`) — payroll line-item master (`BASE`, `ALLOWANCE`, `ATTENDANCE_DRIVEN`, `DEDUCTION`) with optional `AttendanceDriver` (`PRESENT_DAYS`, `ABSENT_DAYS`, `LATE_COUNT`, `LATE_MINUTES`, `EARLY_LEAVE_COUNT`, `LEAVE_DAYS`, `OFFICIAL_DUTY_DAYS`).
- **Penetapan Gaji** — `SalaryAssignmentDto` (`salary_assignments`) — effective-dated (`effectiveFrom`–`effectiveTo`) per-employee compensation rule storing either fixed `amount` or attendance-driven `rate` in integer Rupiah (`BIGINT`).
- **Periode Penggajian** — `PayrollRunDto` (`payroll_runs`) — monthly payroll batch (`ORIGINAL` or `ADJUSTMENT` with `sequence`) moving strictly through `DRAFT`, `SUBMITTED`, and `APPROVED` (`HALF_UP_RUPIAH` rounding), enforcing maker-checker separation of duties (`submittedBy != approvedBy`).
- **Slip Gaji** — `PayslipDetailDto` (`payslips`, `payslip_lines`) — per-employee monthly payroll snapshot freezing attendance metrics, line items, and integer Rupiah `gross`, `deductions`, and `net` totals, with self-service `/payroll/payslips/me` routes for approved runs.
