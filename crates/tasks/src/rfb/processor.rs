use runarchive::Archive;
use rusqlite::{Connection, Statement, Transaction, params};
use std::io::{self, Read};
use std::sync::{Arc, Mutex};
use tokio_util::io::SyncIoBridge;
use tracing::info;

use crate::rfb::db::companies::schema::{SCHEMA_INDEXES_SQL, SCHEMA_SQL as COMPANIES_SCHEMA_SQL};
use crate::rfb::db::companies::{
    Branch, City, Company, Country, EconomicActivity, LegalNature, Qualification, Reason,
    SimplesStatus, Stakeholder,
};
use crate::rfb::db::tracker::SCHEMA_SQL as TRACKER_SCHEMA_SQL;

fn latin1_to_utf8(input: &[u8], output: &mut Vec<u8>) {
    output.clear();
    output.reserve(input.len());
    for &b in input {
        if b < 0x80 {
            output.push(b);
        } else {
            output.push(0xC0 | (b >> 6));
            output.push(0x80 | (b & 0x3F));
        }
    }
}

pub struct Processor {
    conn: Arc<Mutex<Option<Connection>>>,
}

pub struct InsertHandler<T> {
    sql: &'static str,
    execute: fn(&T, &mut Statement<'_>) -> rusqlite::Result<u64>,
}

impl<T> InsertHandler<T> {
    const fn new(
        sql: &'static str,
        execute: fn(&T, &mut Statement<'_>) -> rusqlite::Result<u64>,
    ) -> Self {
        Self { sql, execute }
    }
}

pub trait DbRecord: serde::de::DeserializeOwned + Send + Sized + 'static {
    const HANDLERS: &'static [InsertHandler<Self>];
}

impl DbRecord for Company {
    const HANDLERS: &'static [InsertHandler<Company>] = &[InsertHandler::new(
        "INSERT INTO companies (company_code,legal_name,legal_nature_code,responsible_qualification_code,capital,size,federative_entity) VALUES (?,?,?,?,?,?,?)",
        |record, stmt| {
            stmt.execute(params![
                record.code,
                record.legal_name,
                record.legal_nature_code,
                record.responsible_qualification_code,
                record.capital,
                record.size.map(|v| v as u8),
                record.federative_entity
            ])?;
            Ok(1)
        },
    )];
}

impl DbRecord for Branch {
    const HANDLERS: &'static [InsertHandler<Branch>] = &[
        InsertHandler::new(
            "INSERT INTO branches (company_code,branch_code,is_headquarters,trade_name,status,status_date,status_reason_code,foreign_city_name,country_code,start_date,street_type,street,number,complement,neighborhood,zip_code,state_code,city_code,phone_area_code_1,phone_number_1,phone_area_code_2,phone_number_2,fax_area_code,fax_number,email,special_status,special_status_date) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            |record, stmt| {
                stmt.execute(params![
                    record.company_code,
                    record.branch_code,
                    record.is_headquarters as u8,
                    record.trade_name,
                    record.status.map(|s| s as u8),
                    record.status_date,
                    record.status_reason_code,
                    record.foreign_city_name,
                    record.country_code,
                    record.start_date,
                    record.street_type,
                    record.street,
                    record.number,
                    record.complement,
                    record.neighborhood,
                    record.zip_code,
                    record.state_code,
                    record.city_code,
                    record.phone_area_code_1,
                    record.phone_number_1,
                    record.phone_area_code_2,
                    record.phone_number_2,
                    record.fax_area_code,
                    record.fax_number,
                    record.email,
                    record.special_status,
                    record.special_status_date
                ])?;
                Ok(1)
            },
        ),
        InsertHandler::new(
            "INSERT INTO branches_economic_activities (company_code,branch_code,economic_activity_code,sequence) VALUES (?,?,?,?)",
            |record, stmt| {
                let mut count = 0u64;

                stmt.execute(params![
                    record.company_code,
                    record.branch_code,
                    record.primary_economic_activity_code,
                    1,
                ])?;
                count += 1;

                for (seq, code) in record.secondary_economic_activity_codes.iter().enumerate() {
                    stmt.execute(params![
                        record.company_code,
                        record.branch_code,
                        code,
                        (seq + 2) as i32,
                    ])?;
                    count += 1;
                }

                Ok(count)
            },
        ),
    ];
}

impl DbRecord for Stakeholder {
    const HANDLERS: &'static [InsertHandler<Stakeholder>] = &[InsertHandler::new(
        "INSERT INTO stakeholders (company_code,type,name,document,qualification_code,entry_date,country_code,representative_document,representative_name,representative_qualification_code,age_group) VALUES (?,?,?,?,?,?,?,?,?,?,?)",
        |record, stmt| {
            stmt.execute(params![
                record.company_code,
                record.r#type.map(|v| v as u8),
                record.name,
                record.document,
                record.qualification_code,
                record.entry_date,
                record.country_code,
                record.representative_document,
                record.representative_name,
                record.representative_qualification_code,
                record.age_group
            ])?;
            Ok(1)
        },
    )];
}

impl DbRecord for SimplesStatus {
    const HANDLERS: &'static [InsertHandler<SimplesStatus>] = &[InsertHandler::new(
        "INSERT INTO simples_status (company_code,is_simples,simples_start_date,simples_end_date,is_mei,mei_start_date,mei_end_date) VALUES (?,?,?,?,?,?,?)",
        |record, stmt| {
            stmt.execute(params![
                record.company_code,
                record.is_simples.map(|v| v as u8),
                record.simples_start_date,
                record.simples_end_date,
                record.is_mei.map(|v| v as u8),
                record.mei_start_date,
                record.mei_end_date
            ])?;
            Ok(1)
        },
    )];
}

impl DbRecord for EconomicActivity {
    const HANDLERS: &'static [InsertHandler<EconomicActivity>] = &[InsertHandler::new(
        "INSERT INTO economic_activities (code,description) VALUES (?,?)",
        |record, stmt| {
            stmt.execute(params![record.code, record.description])?;
            Ok(1)
        },
    )];
}

impl DbRecord for City {
    const HANDLERS: &'static [InsertHandler<City>] = &[InsertHandler::new(
        "INSERT INTO cities (code,name) VALUES (?,?)",
        |record, stmt| {
            stmt.execute(params![record.code, record.name])?;
            Ok(1)
        },
    )];
}

impl DbRecord for Country {
    const HANDLERS: &'static [InsertHandler<Country>] = &[InsertHandler::new(
        "INSERT INTO countries (code,name) VALUES (?,?)",
        |record, stmt| {
            stmt.execute(params![record.code, record.name])?;
            Ok(1)
        },
    )];
}

impl DbRecord for LegalNature {
    const HANDLERS: &'static [InsertHandler<LegalNature>] = &[InsertHandler::new(
        "INSERT INTO legal_natures (code,description) VALUES (?,?)",
        |record, stmt| {
            stmt.execute(params![record.code, record.description])?;
            Ok(1)
        },
    )];
}

impl DbRecord for Qualification {
    const HANDLERS: &'static [InsertHandler<Qualification>] = &[InsertHandler::new(
        "INSERT INTO qualifications (code,description) VALUES (?,?)",
        |record, stmt| {
            stmt.execute(params![record.code, record.description])?;
            Ok(1)
        },
    )];
}

impl DbRecord for Reason {
    const HANDLERS: &'static [InsertHandler<Reason>] = &[InsertHandler::new(
        "INSERT INTO reasons (code,description) VALUES (?,?)",
        |record, stmt| {
            stmt.execute(params![record.code, record.description])?;
            Ok(1)
        },
    )];
}

pub enum BatchType {
    Companies,
    Branches,
    Stakeholders,
    SimplesStatus,
    EconomicActivities,
    Cities,
    Countries,
    LegalNatures,
    Qualifications,
    Reasons,
}

impl BatchType {
    fn from_file_prefix(prefix: &str) -> Option<Self> {
        match prefix {
            "Empresas" => Some(BatchType::Companies),
            "Estabelecimentos" => Some(BatchType::Branches),
            "Socios" => Some(BatchType::Stakeholders),
            "Cnaes" => Some(BatchType::EconomicActivities),
            "Motivos" => Some(BatchType::Reasons),
            "Municipios" => Some(BatchType::Cities),
            "Naturezas" => Some(BatchType::LegalNatures),
            "Paises" => Some(BatchType::Countries),
            "Qualificacoes" => Some(BatchType::Qualifications),
            "Simples" => Some(BatchType::SimplesStatus),
            _ => None,
        }
    }

    pub fn process<R: io::Read>(
        self: Box<Self>,
        reader: R,
        tx: &mut Transaction<'_>,
    ) -> Result<(u64, u64), dbase_shared::Error> {
        match *self {
            BatchType::Companies => process_csv::<Company, R>(reader, tx),
            BatchType::Branches => process_csv::<Branch, R>(reader, tx),
            BatchType::Stakeholders => process_csv::<Stakeholder, R>(reader, tx),
            BatchType::SimplesStatus => process_csv::<SimplesStatus, R>(reader, tx),
            BatchType::EconomicActivities => process_csv::<EconomicActivity, R>(reader, tx),
            BatchType::Cities => process_csv::<City, R>(reader, tx),
            BatchType::Countries => process_csv::<Country, R>(reader, tx),
            BatchType::LegalNatures => process_csv::<LegalNature, R>(reader, tx),
            BatchType::Qualifications => process_csv::<Qualification, R>(reader, tx),
            BatchType::Reasons => process_csv::<Reason, R>(reader, tx),
        }
    }
}

impl Processor {
    pub fn new(
        companies_db_path: &str,
        tracker_db_path: &str,
    ) -> Result<Self, dbase_shared::Error> {
        let conn = Connection::open(companies_db_path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = OFF;
             PRAGMA synchronous = OFF;
             PRAGMA locking_mode = EXCLUSIVE;
             PRAGMA temp_store = MEMORY;
             PRAGMA page_size = 4096;
             PRAGMA foreign_keys = OFF;",
        )?;

        conn.execute_batch(COMPANIES_SCHEMA_SQL)?;
        conn.execute_batch(SCHEMA_INDEXES_SQL)?;

        {
            let tracker_conn = Connection::open(tracker_db_path)?;
            tracker_conn.execute_batch(TRACKER_SCHEMA_SQL)?;
        }

        {
            let attach_sql = format!("ATTACH DATABASE '{}' AS tracker", tracker_db_path);
            conn.execute_batch(&attach_sql)?;
        }

        conn.execute_batch("PRAGMA tracker.journal_mode = WAL;")?;

        Ok(Self {
            conn: Arc::new(Mutex::new(Some(conn))),
        })
    }

    pub async fn process_zip_to_db(
        &self,
        uri: &str,
        filename: &str,
        cycle_id: &str,
    ) -> Result<(u64, u64), dbase_shared::Error> {
        let prefix = filename
            .trim_end_matches(".zip")
            .trim_end_matches(|c: char| c.is_ascii_digit());

        let Some(batch_type) = BatchType::from_file_prefix(prefix) else {
            return Err(dbase_shared::Error::Parse(format!(
                "Unknown file type: {}",
                filename
            )));
        };

        info!("Streaming ZIP from URI: {}", uri);
        let mut archive = Archive::open(uri)
            .await
            .map_err(|e| dbase_shared::Error::Io(format!("Failed to open archive: {}", e)))?;

        let files = archive.list_files();
        if files.is_empty() {
            return Err(dbase_shared::Error::Parse("Archive is empty".to_string()));
        }

        let inner_file = files[0].name.clone();
        info!("Extracting {} from archive", inner_file);

        let reader = archive
            .extract_file(&inner_file)
            .await
            .map_err(|e| dbase_shared::Error::Io(format!("Extract error: {}", e)))?;

        let conn_handle = self.conn.clone();
        let batch_type = Box::new(batch_type);
        let filename_str = filename.to_string();
        let cycle_id_str = cycle_id.to_string();
        let filename_clone = filename_str.clone();
        let cycle_id_clone = cycle_id_str.clone();

        let (inserted, errors): (u64, u64) = tokio::task::spawn_blocking(move || {
            let mut conn_guard = conn_handle.lock().unwrap();
            let conn = conn_guard
                .as_mut()
                .ok_or_else(|| dbase_shared::Error::Db("No connection".to_string()))?;

            let mut tx = conn
                .transaction()
                .map_err(|e| dbase_shared::Error::Db(format!("tx begin error: {}", e)))?;

            tx.execute(
                "UPDATE tracker.archive_files SET status = 'processing' WHERE cycle_id = ? AND filename = ?",
                params![&cycle_id_clone, &filename_clone],
            )
            .map_err(|e| dbase_shared::Error::Db(format!("update archive status: {}", e)))?;

            let mut converter = Latin1ToUtf8::new(SyncIoBridge::new(reader));

            let (ins, err) = batch_type.process(&mut converter, &mut tx)?;

            tx.commit()
                .map_err(|e| dbase_shared::Error::Db(format!("commit error: {}", e)))?;

            Ok::<(u64, u64), dbase_shared::Error>((ins, err))
        })
        .await
        .map_err(|e| dbase_shared::Error::Task(format!("task join error: {}", e)))?
        .map_err(|e| dbase_shared::Error::Db(format!("blocking error: {}", e)))?;

        let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        {
            let conn_guard = self.conn.lock().unwrap();
            if let Some(conn) = conn_guard.as_ref() {
                conn.execute(
                    "UPDATE tracker.archive_files SET status = 'processed', processed_at = ? WHERE cycle_id = ? AND filename = ?",
                    params![&now, &cycle_id_str, &filename_str],
                )
                .map_err(|e| dbase_shared::Error::Db(format!("update archive status: {}", e)))?;
            }
        }

        info!(
            "Processed {}: {} inserted, {} errors",
            filename_str, inserted, errors
        );

        Ok((inserted, errors))
    }

    pub fn finish(&self) -> Result<(), dbase_shared::Error> {
        let mut conn_guard = self.conn.lock().unwrap();
        if let Some(conn) = conn_guard.take() {
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
            let _ = conn.close();
        }
        Ok(())
    }
}

impl Drop for Processor {
    fn drop(&mut self) {
        let conn_guard = self.conn.lock().unwrap();
        if let Some(ref conn) = *conn_guard {
            let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        }
    }
}

struct Latin1ToUtf8<R: Read> {
    inner: R,
    latin1_buf: Vec<u8>,
    utf8_buf: Vec<u8>,
    pos: usize,
}

impl<R: Read> Latin1ToUtf8<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            latin1_buf: Vec::with_capacity(65536),
            utf8_buf: Vec::with_capacity(65536),
            pos: 0,
        }
    }

    fn fill(&mut self) -> io::Result<()> {
        loop {
            self.pos = 0;
            self.utf8_buf.clear();
            self.latin1_buf.clear();

            let mut chunk = [0u8; 65536];
            let n = self.inner.read(&mut chunk)?;
            if n == 0 {
                return Ok(());
            }

            latin1_to_utf8(&chunk[..n], &mut self.utf8_buf);

            if !self.utf8_buf.is_empty() {
                return Ok(());
            }
        }
    }
}

impl<R: Read> Read for Latin1ToUtf8<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.utf8_buf.len() {
            self.fill()?;
            if self.utf8_buf.is_empty() {
                return Ok(0);
            }
        }

        let available = self.utf8_buf.len() - self.pos;
        let to_copy = available.min(into.len());
        into[..to_copy].copy_from_slice(&self.utf8_buf[self.pos..self.pos + to_copy]);
        self.pos += to_copy;
        Ok(to_copy)
    }
}

pub fn process_csv<T: DbRecord, R: io::Read>(
    reader: R,
    tx: &mut Transaction<'_>,
) -> Result<(u64, u64), dbase_shared::Error> {
    let mut stmts: Vec<_> = T::HANDLERS
        .iter()
        .map(|h| {
            tx.prepare(h.sql)
                .map_err(|e| dbase_shared::Error::Db(e.to_string()))
        })
        .collect::<Result<_, _>>()?;

    let mut csv_reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(b';')
        .from_reader(reader);

    let mut total_inserted = 0u64;
    let mut total_errors = 0u64;
    let mut line = 0u64;

    for result in csv_reader.deserialize::<T>() {
        line += 1;
        let record = match result {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("CSV parse error at line {}: {}", line, e);
                total_errors += 1;
                continue;
            }
        };

        for (handler, stmt) in T::HANDLERS.iter().zip(stmts.iter_mut()) {
            match (handler.execute)(&record, &mut *stmt) {
                Ok(count) => total_inserted += count,
                Err(e) => {
                    tracing::warn!(
                        "DB insert error at line {} ({}): {}",
                        line,
                        handler.sql.split(' ').next().unwrap_or(handler.sql),
                        e
                    );
                    total_errors += 1;
                }
            }
        }
    }

    Ok((total_inserted, total_errors))
}
