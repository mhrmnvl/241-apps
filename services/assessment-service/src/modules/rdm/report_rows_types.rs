use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct PhpRecord<T>(pub HashMap<String, T>);

impl<T> Default for PhpRecord<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for PhpRecord<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PhpRecordVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for PhpRecordVisitor<T> {
            type Value = PhpRecord<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object, an empty JSON array, or null")
            }

            fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(PhpRecord::default())
            }

            fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(PhpRecord::default())
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(PhpRecord::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut out = HashMap::new();
                while let Some((k, v)) = map.next_entry::<String, T>()? {
                    out.insert(k, v);
                }
                Ok(PhpRecord(out))
            }
        }

        deserializer.deserialize_any(PhpRecordVisitor(PhantomData))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RdmStudent {
    pub siswa_id: String,
    #[serde(default)]
    pub siswa_nis: Option<String>,
    #[serde(default)]
    pub siswa_nisn: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RdmStoredReport {
    #[serde(default)]
    pub rapor_nilai: Value,
    #[serde(default)]
    pub rapor_predikat: Option<String>,
    #[serde(default)]
    pub rapor_deskripsi: Option<String>,
    #[serde(default)]
    pub rapor_deskmin: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RdmComponent {
    pub komponennilai_id: String,
    #[serde(default)]
    pub komponennilai_materi: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RdmElectiveStudent {
    pub siswa_id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RdmGradesReply {
    #[serde(default)]
    pub komponen: Option<Vec<RdmComponent>>,
    #[serde(default)]
    pub datanilai: Option<PhpRecord<PhpRecord<Value>>>,
    #[serde(default)]
    pub datapredikat: Option<PhpRecord<PhpRecord<Value>>>,
    #[serde(default)]
    pub datapas: Option<PhpRecord<Value>>,
    #[serde(default)]
    pub datarapor: Option<PhpRecord<RdmStoredReport>>,
    #[serde(default)]
    pub siswapilihan: Option<Vec<RdmElectiveStudent>>,
}
