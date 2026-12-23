#!/usr/bin/env python3
import json
import pathlib
import re
import sys
from collections import defaultdict

AREAS = ("apps", "crates", "packages", "services")
SUFFIXES = {".rs", ".ts", ".vue", ".js", ".mjs"}
SKIPPED_FOLDERS = {"node_modules", "dist", "target", "generated", "coverage"}
GENERATED_CLIENT_RE = re.compile(r"packages/[a-z]+-api/src/")
WORDS = set(
    """
    absen absensi acara agama ahad ajaran akademik akta alamat alpa anggaran artikel asrama ayah
    barang batal bayar beasiswa belum benar beranda berita berkas biaya biodata buku bulan cadangan
    cakupan cari catatan cetak cuti daftar dana denda deskripsi dikerjakan dinas diri diterima
    dokumen ekskul fasilitas fiqih foto gaji galeri ganjil gedung gelombang genap golongan guru
    hadir hafalan halaman hapus harga hari hasil ibu identitas isian izin jabatan jadwal jawaban
    jenis judul jumlah jurusan kalender kamar kamis kas kasus kategori kegiatan kehadiran kelamin
    kelas keluar kembali kepala kepeg kepesantrenan keterangan kirim kobong kompleks kondisi konseling
    kontak kosong kuota kunci lahir legger lembur lengkap libur lulus madrasah mapel masuk menit
    minggu muatan mulai murid nahwu nama naskah nilai nomor orang panggilan pangkat pegawai pekerjaan
    pelanggaran pemasukan pembayaran pendaftar pendaftaran pendidikan penerima pengawas pengeluaran
    penghasilan pengirim pengumuman perihal periode persentase pesantren peserta pilih pinjam poin
    pondok potongan predikat prestasi profil pukul pulang rabu rapor rebutan rekap rtrw ruang sakit
    salah sampul santri satuan sejarah sekolah selasa seleksi selesai senin setoran siakad sikap
    simpan siswa soal stok sudah sumatif surat tabungan tagihan tahun tambah tanggal tempat terima
    terlambat tidak tingkat tolak tujuan tunjangan ubah ujian umum undur uraian verifikasi visi
    waktu wali
    """.split()
)
RUST_RE = re.compile(
    r"//[^\n]*|/\*.*?\*/|b?r(#*)\".*?\"\1|b?\"(?:\\.|[^\"\\])*\""
    r"|b?'(?:\\[^\n]*?|[^'\\])'|(?P<name>[A-Za-z_][A-Za-z0-9_]*)",
    re.S,
)
SCRIPT_RE = re.compile(
    r"//[^\n]*|/\*.*?\*/|\"(?:\\.|[^\"\\\n])*\"|'(?:\\.|[^'\\\n])*'"
    r"|(?<=[(,=:\[!&|?{;])\s*/(?![/*])(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\n])+/[a-z]*"
    r"|(?P<template>`(?:\\.|[^`\\])*`)|(?P<name>[A-Za-z_$][A-Za-z0-9_$]*)",
    re.S,
)
VUE_SCRIPT_RE = re.compile(r"<script[^>]*>(.*?)</script>", re.S)
PLACEHOLDER_RE = re.compile(r"\$\{([^}]*)\}")
PART_RE = re.compile(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+")


def is_indonesian(name: str) -> bool:
    return any(part.lower() in WORDS for part in PART_RE.findall(name))


def script_names(source: str) -> list[str]:
    names = []
    for match in SCRIPT_RE.finditer(source):
        if match["name"]:
            names.append(match["name"])
        elif match["template"]:
            for inner in PLACEHOLDER_RE.findall(match["template"]):
                names += script_names(inner)
    return names


def names_in(path: pathlib.Path) -> list[str]:
    source = path.read_text(encoding="utf-8")
    if path.suffix == ".rs":
        return [match["name"] for match in RUST_RE.finditer(source) if match["name"]]
    if path.suffix == ".vue":
        source = "\n".join(VUE_SCRIPT_RE.findall(source))
    return script_names(source)


def source_files(root: pathlib.Path):
    for area in AREAS:
        for folder, folders, files in (root / area).walk():
            folders[:] = sorted(set(folders) - SKIPPED_FOLDERS)
            for file in sorted(files):
                path = folder / file
                rel = path.relative_to(root).as_posix()
                if path.suffix in SUFFIXES and not GENERATED_CLIENT_RE.match(rel):
                    yield path, rel


def main(_args: list[str], root: pathlib.Path) -> int:
    baseline = json.loads(
        (root / "scripts/english-names-baseline.json").read_text(encoding="utf-8")
    )
    found: dict[str, list[str]] = defaultdict(list)
    for path, rel in source_files(root):
        area, inner = "/".join(rel.split("/")[:2]), rel.split("/")[2:]
        allowed = baseline["allow"].get(area, [])
        for name in [*inner, *names_in(path)]:
            if name not in allowed and is_indonesian(name):
                found[area].append(f"{rel}: {name}")
    failed = False
    for area, places in sorted(found.items()):
        limit = baseline["frozen"].get(area, 0)
        if len(places) <= limit:
            continue
        failed = True
        print(f"{area}: {len(places)} Indonesian names, allowed {limit}")
        if limit == 0:
            print("\n".join(f"  {place}" for place in places))
    if failed:
        print("Code uses English names; Indonesian belongs in UI text only.")
        return 1
    print("English names OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:], pathlib.Path(__file__).resolve().parent.parent))
