use super::models::{
    SchoolProfileAboutDto, SchoolProfileEditorialDto, SchoolProfileHeroDto,
    SchoolProfileHeroSlideDto,
};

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
            "Bai'at Santri",
            "Upacara rutin tempat santri berikrar dan menumbuhkan kedisiplinan.",
            "Santri berbaris khidmat dalam upacara bai'at di MTs Persis 241 Al-Ikhlash",
        ),
        slide(
            "/hero/tahfidz.webp",
            "Tahfidz Al-Qur'an",
            "Program unggulan madrasah untuk mencetak generasi penghafal Al-Qur'an.",
            "Santri menghafal Al-Qur'an bersama pembimbing",
        ),
        slide(
            "/hero/mabit-rg.webp",
            "Mabit Rijaalul Ghad",
            "Program pembentukan iman, takwa, dan karakter santri melalui bina malam.",
            "Santri mengikuti mabit Rijaalul Ghad",
        ),
        slide(
            "/hero/mabit-ug.webp",
            "Mabit Ummahatul Ghad",
            "Program pembentukan iman, takwa, dan karakter santri melalui bina malam.",
            "Santri mengikuti mabit Ummahatul Ghad",
        ),
        slide(
            "/hero/rapat-orangtua.webp",
            "Rapat Orang Tua",
            "Madrasah dan orang tua berjalan bersama.",
            "Orang tua santri menghadiri pertemuan di madrasah",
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
            headline: "Ilmu syariah, akhlak, dan sains dalam satu keseharian madrasah."
                .to_owned(),
            description: "Madrasah Tsanawiyah Persis 241 Al-Ikhlash memadukan Kurikulum Merdeka dan pendidikan kepesantrenan Persis."
                .to_owned(),
            primary_cta_label: "Daftar Santri Baru".to_owned(),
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
    }
}
