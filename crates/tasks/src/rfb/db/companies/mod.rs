mod init;
pub mod schema;

pub use schema::{SCHEMA_INDEXES_SQL, SCHEMA_SQL};

use crate::rfb::parser::{
    deserialize_age_group, deserialize_bool_field, deserialize_clean_string,
    deserialize_optional_bool_field, deserialize_optional_enum, deserialize_optional_ptbr_float,
    deserialize_rfb_date, deserialize_secondary_cnaes,
};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// 1. Reference / Lookup entities (small tables loaded from single ZIPs)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct City {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct EconomicActivity {
    pub code: String,
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct LegalNature {
    pub code: String,
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Qualification {
    pub code: String,
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Reason {
    pub code: String,
    pub description: String,
}

// ---------------------------------------------------------------------------
// 2. Company (Empresas*.zip)
// ---------------------------------------------------------------------------

/// Porte da empresa.  Os valores são os códigos da RFB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum CompanySize {
    NotInformed = 0,
    Micro = 1,
    Small = 3,
    Others = 5,
}

impl From<u8> for CompanySize {
    fn from(n: u8) -> Self {
        match n {
            0 => CompanySize::NotInformed,
            1 => CompanySize::Micro,
            3 => CompanySize::Small,
            5 => CompanySize::Others,
            _ => panic!("invalid CompanySize: {}", n),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Company {
    pub code: String,
    pub legal_name: String,
    pub legal_nature_code: String,
    pub responsible_qualification_code: String,
    #[serde(deserialize_with = "deserialize_optional_ptbr_float")]
    pub capital: Option<f64>,
    #[serde(deserialize_with = "deserialize_optional_enum")]
    pub size: Option<CompanySize>,
    #[serde(deserialize_with = "deserialize_clean_string")]
    pub federative_entity: Option<String>,
}

// ---------------------------------------------------------------------------
// 3. Branch / Establishment (Estabelecimentos*.zip)
// ---------------------------------------------------------------------------

/// Status do estabelecimento.  Os valores são os códigos da RFB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[repr(u8)]
pub enum BranchStatus {
    Null = 1,
    Active = 2,
    Suspended = 3,
    Inapt = 4,
    Closed = 8,
}

impl From<u8> for BranchStatus {
    fn from(n: u8) -> Self {
        match n {
            1 => BranchStatus::Null,
            2 => BranchStatus::Active,
            3 => BranchStatus::Suspended,
            4 => BranchStatus::Inapt,
            8 => BranchStatus::Closed,
            _ => panic!("invalid BranchStatus: {}", n),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Branch {
    pub company_code: String,

    pub branch_code: String,

    pub verifier_digit: String,

    #[serde(deserialize_with = "deserialize_bool_field")]
    pub is_headquarters: bool,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub trade_name: Option<String>,

    #[serde(deserialize_with = "deserialize_optional_enum")]
    pub status: Option<BranchStatus>,

    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub status_date: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub status_reason_code: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub foreign_city_name: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub country_code: Option<String>,

    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub start_date: Option<String>,

    pub primary_economic_activity_code: String,

    #[serde(deserialize_with = "deserialize_secondary_cnaes")]
    pub secondary_economic_activity_codes: Vec<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub street_type: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub street: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub number: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub complement: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub neighborhood: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub zip_code: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub state_code: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub city_code: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub phone_area_code_1: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub phone_number_1: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub phone_area_code_2: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub phone_number_2: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub fax_area_code: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub fax_number: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub email: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub special_status: Option<String>,

    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub special_status_date: Option<String>,
}

// ---------------------------------------------------------------------------
// 4. Branch Economic Activity (Estabelecimentos*.zip – same file, separate
//    struct for the secondary table)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct BranchEconomicActivity {
    pub company_code: String,
    pub branch_code: String,
    pub economic_activity_code: String,
    pub sequence: i32,
}

// ---------------------------------------------------------------------------
// 5. Simples / MEI (Simples*.zip)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct SimplesStatus {
    pub company_code: String,
    #[serde(deserialize_with = "deserialize_optional_bool_field")]
    pub is_simples: Option<bool>,
    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub simples_start_date: Option<String>,
    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub simples_end_date: Option<String>,
    #[serde(deserialize_with = "deserialize_optional_bool_field")]
    pub is_mei: Option<bool>,
    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub mei_start_date: Option<String>,
    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub mei_end_date: Option<String>,
}

// ---------------------------------------------------------------------------
// 6. Stakeholder / Sócio (Socios*.zip)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum StakeholderType {
    Legal = 1,
    Physical = 2,
    Foreign = 3,
}

impl From<u8> for StakeholderType {
    fn from(n: u8) -> Self {
        match n {
            1 => StakeholderType::Legal,
            2 => StakeholderType::Physical,
            3 => StakeholderType::Foreign,
            _ => panic!("invalid StakeholderType: {}", n),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Stakeholder {
    pub company_code: String,

    #[serde(deserialize_with = "deserialize_optional_enum")]
    pub r#type: Option<StakeholderType>,

    pub name: String,

    pub document: String,

    pub qualification_code: String,

    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub entry_date: Option<String>,

    #[serde(deserialize_with = "deserialize_rfb_date")]
    pub country_code: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub representative_document: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub representative_name: Option<String>,

    #[serde(deserialize_with = "deserialize_clean_string")]
    pub representative_qualification_code: Option<String>,

    #[serde(deserialize_with = "deserialize_age_group")]
    pub age_group: Option<u8>,
}
