import urllib.parse
from datetime import timedelta


def seed_profile(site):
    path = "/portal/school-profile"
    profile = site.get("portal", path)
    revision = {key: profile[key] for key in ("draftUpdatedAt", "publishedAt") if profile.get(key)}
    content = {
        "hero": {"headline": "Madrasah Contoh", "description": "Belajar bersama dan tumbuh dengan akhlak baik.",
                 "primaryCtaLabel": "Info pendaftaran", "primaryCtaUrl": "/admission", "slides": []},
        "about": {"principalGreetingTitle": "Selamat datang", "principalGreetingBody": "Mari belajar dengan tekun dan saling membantu.",
                  "history": "Madrasah fiktif ini berdiri pada 2000 untuk latihan pengelolaan situs.",
                  "vision": "Belajar, berkarya, dan berakhlak baik.", "missions": ["Membiasakan membaca setiap hari.", "Bekerja sama saat belajar."],
                  "serviceHours": "Senin sampai Jumat, pukul 08.00–14.00."},
        "highlights": [{"title": "Pojok baca", "description": "Berbagi bacaan dan menceritakan kembali isinya."},
                       {"title": "Tunas kacang", "description": "Mencatat pertumbuhan tanaman setiap pagi."},
                       {"title": "Pramuka", "description": "Berkemah dan belajar mandiri bersama teman."}],
        "structure": {"roles": [{"id": "head", "name": "Kepala Madrasah", "duty": "Mengoordinasikan kegiatan belajar.", "level": 1},
                                {"id": "deputy", "name": "Wakil Kepala Madrasah", "duty": "Membantu kepala mengurus akademik.", "level": 2},
                                {"id": "clerk", "name": "Petugas surat", "duty": "Melayani permintaan surat warga madrasah.", "level": 3},
                                {"id": "treasurer", "name": "Bendahara", "duty": "Mengelola keuangan madrasah.", "level": 2},
                                {"id": "librarian", "name": "Pustakawan", "duty": "Merawat koleksi perpustakaan.", "level": 3}],
                      "needs": [{"label": "Surat keterangan aktif", "roleId": "clerk"},
                                {"label": "Rincian biaya", "roleId": "treasurer"},
                                {"label": "Informasi kegiatan", "roleId": "head"},
                                {"label": "Pinjam buku", "roleId": "librarian"}]},
        "uniforms": [{"dayOfWeek": day, "outfit": outfit} for day, outfit in
                     enumerate(("WHITE_BROWN", "WHITE_BROWN", "LOGO_BATIK", "LOGO_BATIK", "BLUE_GOLD", "SCOUT"), start=1)],
        "pillars": [{"title": "Tekun", "text": "Belajar dengan sungguh-sungguh."},
                    {"title": "Jujur", "text": "Menyampaikan hal yang benar."},
                    {"title": "Peduli", "text": "Membantu teman yang membutuhkan."}],
        "supportWays": [{"title": "Berbagi bacaan", "text": "Tanyakan buku yang dibutuhkan kepada petugas."}],
        "safetyGuides": {"victim": ["Ceritakan kepada guru yang dipercaya."], "witness": ["Beri tahu guru."],
                         "parent": ["Dengarkan anak dan hubungi wali kelas."]},
        "milestones": [{"year": "2000", "title": "Peresmian madrasah contoh", "text": "Ruang belajar pertama dibuka."},
                       {"year": "2005", "title": "Perpustakaan kecil", "text": "Sudut baca dibuat untuk warga madrasah."},
                       {"year": "2012", "title": "Laboratorium sederhana", "text": "Tempat praktik sains ditambahkan."},
                       {"year": "2020", "title": "Kelas daring", "text": "Pelajaran diteruskan dari rumah selama pandemi."}],
        "dayActivities": [{"startTime": "07:00", "title": "Apel pagi", "text": "Berkumpul sebelum pelajaran dimulai."},
                          {"startTime": "07:30", "title": "Mengaji", "text": "Membaca Al-Qur'an bersama guru."},
                          {"startTime": "08:00", "title": "Pelajaran pertama", "text": "Diskusi bersama teman sekelas."},
                          {"startTime": "09:30", "title": "Istirahat", "text": "Bermain dan makan bekal."},
                          {"startTime": "10:00", "title": "Pelajaran kedua", "text": "Mengerjakan tugas dari guru."},
                          {"startTime": "12:00", "title": "Pulang", "text": "Mempersiapkan bekal untuk besok."}],
        "organizations": [{"name": "Komite Contoh", "text": "Wali siswa bertemu untuk membahas dukungan belajar."}],
        "letters": [{"name": "Surat keterangan aktif", "needs": ["Nama dan kelas", "Tujuan penggunaan surat"]},
                    {"name": "Surat izin", "needs": ["Nama siswa", "Hari dan tanggal", "Alasan izin"]},
                    {"name": "Surat keterangan baik", "needs": ["Nama siswa", "Kelas"]}],
        "facilities": [{"building": "LIBRARY", "name": "Pojok baca", "text": "Tempat membaca dan meminjam buku."},
                       {"building": "MOSQUE", "name": "Masjid madrasah", "text": "Tempat ibadah dan mengaji."},
                       {"building": "LABORATORY", "name": "Laboratorium sains", "text": "Tempat praktik pelajaran sains."},
                       {"building": "FIELD", "name": "Lapangan olahraga", "text": "Tempat berolahraga dan upacara."}],
        "graduates": [{"name": "Madrasah aliyah", "interest": "Pelajaran agama", "text": "Lanjutkan belajar agama dan pelajaran umum.",
                       "schools": ["MA Contoh 1"]},
                      {"name": "Sekolah kejuruan", "interest": "Keterampilan praktik", "text": "Pilih bidang praktik yang diminati.", "schools": []}],
        "visit": {"days": [1, 3, 5], "times": ["09:00", "11:00"], "maxPeople": 10},
    }
    saved = site.call("portal", "PUT", path + "/draft?" + urllib.parse.urlencode(revision), content)
    revision.update(draftUpdatedAt=saved["draftUpdatedAt"])
    site.add("portal", path + "/publish?" + urllib.parse.urlencode(revision))


def seed_public_content(site, year, semester, staff, student_ids, today):
    seed_profile(site)

    def publish(collection, **fields):
        path = "/portal/" + collection
        item = site.add("portal", path, **fields)
        site.add("portal", "%s/%s/publish" % (path, item["id"]), version=item["version"])

    for kind, role, body in (
        ("STUDENT", "Siswa", "Kami bergantian menjelaskan isi bacaan di depan kelas."),
        ("PARENT", "Wali", "Kami menyediakan waktu untuk membaca bersama di rumah."),
        ("ALUMNI", "Alumni", "Saya masih memakai catatan belajar untuk menyusun jadwal."),
    ):
        for number in range(1, 4):
            publish("stories", kind=kind, name=f"{role} Contoh {number}", detail="Warga madrasah contoh", body=body)
    for kind, title, body in (
        ("POEM", "Pagi di kelas", "Buku terbuka, hari pun mulai. Kami belajar dan saling menemani."),
        ("CALLIGRAPHY", "Garis dan lengkung", "Latihan menulis huruf dengan jarak yang rapi."),
        ("SHORT_STORY", "Buku yang pindah meja", "Kami menemukan buku yang tertinggal lalu mengembalikannya."),
        ("SCIENCE_PROJECT", "Tunas kacang", "Kami mencatat tinggi tunas setiap pagi selama sepekan."),
        ("DRAWING", "Sudut kelas", "Gambar meja, jendela, dan tanaman dalam pot."),
        ("BOOK_REVIEW", "Buku tentang kebun", "Buku ini menjelaskan cara merawat tanaman dengan kalimat pendek."),
    ):
        for number in range(1, 3):
            publish("works", kind=kind, title=f"{title} {number}", body=body, studentName=f"Siswa Contoh {number}", className="VII-A")
    for employee, message in zip(staff.values(), (
        "Baca petunjuk hingga selesai sebelum mulai mengerjakan tugas.",
        "Catat satu pertanyaan setiap kali membaca bab baru.",
        "Berkabar kepada guru jika ada tugas yang belum dipahami.",
        "Luangkan waktu untuk memeriksa kembali hasil pekerjaanmu.",
    )):
        publish("employee-messages", employeeId=employee["id"], message=message)

    for index, student in enumerate(student_ids[:3]):
        enrollment = site.get("academic", f"/student-enrollments?studentId={student}&semesterId={semester['id']}")[0]
        site.add("academic", "/achievements", enrollmentId=enrollment["id"], semesterId=semester["id"],
                 name=("Lomba baca", "Lomba sains", "Lomba kelas")[index], rank="Juara 1", isPublic=index < 2)
    calendar_type = site.add("academic", "/academic-calendar-types", name="Kegiatan Contoh")
    for index, title in enumerate(("Pekan membaca", "Pameran sains", "Rapat persiapan")):
        day = (today + timedelta(days=index)).isoformat()
        site.add("academic", "/academic-calendars", academicYearId=year["id"],
                 typeId=calendar_type["id"], title=title, startDate=day, endDate=day, isPublic=index < 2)

