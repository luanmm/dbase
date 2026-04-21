mod resources;
mod schema;

pub use resources::TransactionGuard;
pub use schema::SCHEMA_SQL;

/// Status de um ciclo de atualização (mês/diretório WebDAV).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCycleStatus {
    Pending,
    Processing,
    Processed,
    Skipped,
}

impl UpdateCycleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Processing => "processing",
            Self::Processed => "processed",
            Self::Skipped => "skipped",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(Self::Pending),
            "processing" => Some(Self::Processing),
            "processed" => Some(Self::Processed),
            "skipped" => Some(Self::Skipped),
            _ => None,
        }
    }
}

/// Status de um arquivo ZIP individual dentro de um ciclo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFileStatus {
    /// Arquivo registrado mas ainda não processado.
    Pending,
    /// Arquivo sendo extraído/insert no momento.
    Processing,
    /// Arquivo processado com sucesso (commit feito).
    Processed,
}

impl ArchiveFileStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Processing => "processing",
            Self::Processed => "processed",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(Self::Pending),
            "processing" => Some(Self::Processing),
            "processed" => Some(Self::Processed),
            _ => None,
        }
    }
}

/// Representação de um ciclo de atualização (mês).
#[derive(Debug, Clone)]
pub struct UpdateCycle {
    pub cycle_id: String,
    pub status: UpdateCycleStatus,
    pub checked_at: Option<String>,
    pub swap_at: Option<String>,
}

/// Representação de um arquivo ZIP rastreado dentro de um ciclo.
#[derive(Debug, Clone)]
pub struct ArchiveFile {
    pub id: Option<i64>,
    pub cycle_id: String,
    pub filename: String,
    pub file_type: String,
    pub file_index: Option<i64>,
    pub size_bytes: Option<i64>,
    pub status: ArchiveFileStatus,
    pub processed_at: Option<String>,
}

/// Extrai o tipo e índice do nome do arquivo (ex: "Empresas0.zip" -> ("Empresas", Some(0))).
pub fn parse_zip_filename(filename: &str) -> (String, Option<i64>) {
    // Remove .zip suffix
    let base = filename.strip_suffix(".zip").unwrap_or(filename);

    // Find trailing digits
    let mut split_pos = base.len();
    for (i, ch) in base.char_indices().rev() {
        if ch.is_ascii_digit() {
            split_pos = i;
        } else {
            break;
        }
    }

    if split_pos < base.len() && split_pos > 0 {
        let file_type = base[..split_pos].to_string();
        let file_index = base[split_pos..].parse::<i64>().ok();
        (file_type, file_index)
    } else {
        (base.to_string(), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_numbered() {
        let (ft, fi) = parse_zip_filename("Empresas0.zip");
        assert_eq!(ft, "Empresas");
        assert_eq!(fi, Some(0));

        let (ft, fi) = parse_zip_filename("Estabelecimentos10.zip");
        assert_eq!(ft, "Estabelecimentos");
        assert_eq!(fi, Some(10));
    }

    #[test]
    fn test_parse_non_numbered() {
        let (ft, fi) = parse_zip_filename("Cnaes.zip");
        assert_eq!(ft, "Cnaes");
        assert_eq!(fi, None);

        let (ft, fi) = parse_zip_filename("Simples.zip");
        assert_eq!(ft, "Simples");
        assert_eq!(fi, None);
    }
}
