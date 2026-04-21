// pub use crate::rfb::db::companies::schema::{SCHEMA_INDEXES_SQL, SCHEMA_SQL};

// use rusqlite::{Connection, Result};
// use std::path::Path;

// pub fn init_schema(conn: &Connection) -> Result<()> {
//     conn.execute_batch(SCHEMA_SQL);
//     Ok(())
// }

// pub fn init_indexes(conn: &Connection) -> Result<()> {
//     conn.execute_batch(SCHEMA_INDEXES_SQL);
//     Ok(())
// }

// pub fn blue_green_swap<P: AsRef<Path>>(db_dir: P, green_name: &str) -> Result<()> {
//     let dir = db_dir.as_ref();
//     let blue_path = dir.join("companies.db");
//     let green_path = dir.join(green_name);

//     if green_path.exists() {
//         if blue_path.exists() {
//             std::fs::remove_file(&blue_path)
//                 .map_err(|_e| rusqlite::Error::InvalidPath(blue_path.to_path_buf()))?;
//         }
//         std::fs::rename(&green_path, &blue_path)
//             .map_err(|_e| rusqlite::Error::InvalidPath(green_path.to_path_buf()))?;
//     }
//     Ok(())
// }
