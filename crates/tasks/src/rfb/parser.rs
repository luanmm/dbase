use serde::{Deserialize, Deserializer};

pub fn deserialize_clean_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(val) => {
            let sanitized = val.replace("***000000**", "");
            let trimmed = sanitized.trim();
            if trimmed.is_empty()
                || trimmed.chars().all(|c| c == '0')
                || trimmed.eq_ignore_ascii_case("S/N")
                || trimmed.eq_ignore_ascii_case("SN")
                || trimmed.eq_ignore_ascii_case("S N")
                || trimmed.eq_ignore_ascii_case("NULL")
            {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
        None => Ok(None),
    }
}

pub fn deserialize_age_group<'de, D>(deserializer: D) -> Result<Option<u8>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<u8> = Option::deserialize(deserializer)?;
    match s {
        Some(val) => {
            if val == 0 {
                Ok(None)
            } else {
                Ok(Some(val))
            }
        }
        None => Ok(None),
    }
}

pub fn deserialize_rfb_date<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(val) => {
            let trimmed = val.trim();
            if trimmed.len() != 8 || trimmed == "00000000" {
                Ok(None)
            } else {
                let formatted = format!("{}-{}-{}", &trimmed[0..4], &trimmed[4..6], &trimmed[6..8]);
                Ok(Some(formatted))
            }
        }
        None => Ok(None),
    }
}

pub fn deserialize_optional_bool_field<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(val) => {
            let trimmed = val.trim();
            if trimmed.eq_ignore_ascii_case("TRUE")
                || trimmed.eq_ignore_ascii_case("S")
                || trimmed.eq_ignore_ascii_case("Y")
                || trimmed.eq("1")
            {
                Ok(Some(true))
            } else if !trimmed.is_empty() {
                Ok(Some(false))
            } else {
                Ok(None)
            }
        }
        None => Ok(None),
    }
}

pub fn deserialize_bool_field<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<bool> = deserialize_optional_bool_field(deserializer)?;
    match s {
        Some(val) => Ok(val),
        None => Ok(false),
    }
}

pub fn deserialize_optional_enum<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: serde::de::DeserializeOwned + From<u8>,
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(ref val) => {
            let trimmed = val.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                if let Ok(n) = trimmed.parse::<u8>() {
                    return Ok(Some(T::from(n)));
                }
                Ok(None)
            }
        }
        None => Ok(None),
    }
}

pub fn deserialize_optional_ptbr_float<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(val) => {
            let trimmed = val.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                let normalized = trimmed.replace(',', ".");
                normalized
                    .parse::<f64>()
                    .map(Some)
                    .map_err(serde::de::Error::custom)
            }
        }
        None => Ok(None),
    }
}

pub fn deserialize_secondary_cnaes<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(val) => {
            let list: Vec<String> = val
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != "0000000")
                .collect();
            Ok(list)
        }
        None => Ok(vec![]),
    }
}

pub fn parse_zip_filename(filename: &str) -> (&str, i32) {
    let stem = filename.trim_end_matches(".zip");
    let idx = stem
        .rfind(|c: char| !c.is_ascii_digit())
        .map(|i| i + 1)
        .unwrap_or(0);
    let prefix = &stem[..idx];
    let index: i32 = stem[idx..].parse().unwrap_or(0);
    (prefix, index)
}
