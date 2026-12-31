use super::guides::SchoolProfileSafetyGuidesDto;
use super::models::{
    SchoolProfileAboutDto, SchoolProfileEditorialDto, SchoolProfileHeroDto,
    SchoolProfileHeroSlideDto,
};
use super::structure::SchoolProfileStructureDto;

fn slide(built_in_src: &str, title: &str, caption: &str, alt: &str) -> SchoolProfileHeroSlideDto {
    SchoolProfileHeroSlideDto {
        file_id: None,
        built_in_src: Some(built_in_src.to_owned()),
        title: title.to_owned(),
        caption: caption.to_owned(),
        alt: alt.to_owned(),
    }
}

fn default_hero_slides() -> Vec<SchoolProfileHeroSlideDto> {
    vec![
        slide(
            "/hero/baiat.webp",
            "Bai'at Siswa",
            "Upacara rutin tempat siswa berikrar dan menumbuhkan kedisiplinan.",
            "Siswa berbaris khidmat dalam upacara bai'at di MTs Persis 241 Al-Ikhlash",
        ),
        slide(
            "/hero/tahfidz.webp",
            "Tahfidz Al-Qur'an",
            "Program unggulan madrasah untuk mencetak generasi penghafal Al-Qur'an.",
            "Siswa menghafal Al-Qur'an bersama pembimbing",
        ),
        slide(
            "/hero/mabit-rg.webp",
            "Mabit Rijaalul Ghad",
            "Program pembentukan iman, takwa, dan karakter siswa melalui bina malam.",
            "Siswa mengikuti mabit Rijaalul Ghad",
        ),
        slide(
            "/hero/mabit-ug.webp",
            "Mabit Ummahatul Ghad",
            "Program pembentukan iman, takwa, dan karakter siswa melalui bina malam.",
            "Siswa mengikuti mabit Ummahatul Ghad",
        ),
        slide(
            "/hero/rapat-orangtua.webp",
            "Rapat Orang Tua",
            "Madrasah dan orang tua berjalan bersama.",
            "Orang tua siswa menghadiri pertemuan di madrasah",
        ),
        slide(
            "/hero/inhouse-training.webp",
            "In-House Training Guru",
            "Guru terus belajar demi mutu pendidikan yang lebih baik.",
            "Guru mengikuti in-house training",
        ),
        slide(
            "/hero/rapat-evaluasi.webp",
            "Rapat Evaluasi",
            "Evaluasi bersama agar pembelajaran terus membaik.",
            "Guru dan staf dalam rapat evaluasi",
        ),
    ]
}

pub(crate) fn default_editorial() -> SchoolProfileEditorialDto {
    SchoolProfileEditorialDto {
        hero: SchoolProfileHeroDto {
            headline: "Cinta, Bangga, Al-Ikhlash Juara".to_owned(),
            description: "Madrasah Tsanawiyah Persis 241 Al-Ikhlash memadukan Kurikulum Merdeka dengan pendidikan kepesantrenan Persis, berlandaskan Al-Qur'an dan Sunnah."
                .to_owned(),
            primary_cta_label: "Daftar Siswa Baru".to_owned(),
            primary_cta_url: "https://admission.mts241alikhlash.sch.id".to_owned(),
            slides: default_hero_slides(),
        },
        about: SchoolProfileAboutDto {
            principal_greeting_title: None,
            principal_greeting_body: None,
            principal_photo_file_id: None,
            history: None,
            vision: None,
            missions: Vec::new(),
            service_hours: None,
            accreditation: None,
        },
        highlights: Vec::new(),
        gravity_pills: Vec::new(),
        structure: SchoolProfileStructureDto::default(),
        downloads: Vec::new(),
        organizations: Vec::new(),
        milestones: Vec::new(),
        graduates: Vec::new(),
        day_activities: Vec::new(),
        letters: Vec::new(),
        facilities: Vec::new(),
        uniforms: Vec::new(),
        video: None,
        visit: None,
        pillars: Vec::new(),
        support_ways: Vec::new(),
        safety_guides: SchoolProfileSafetyGuidesDto::default(),
    }
}
