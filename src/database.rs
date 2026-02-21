use std::{
    collections::HashMap,
    fmt::{self, Display},
    fs::{File, OpenOptions},
    io::{BufReader, Write},
    str::FromStr,
    sync::{OnceLock, RwLock},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

enum SpecialKeywords {
    Dot,
}

impl FromStr for SpecialKeywords {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "." => Ok(SpecialKeywords::Dot),
            _ => Err(format!("Unknown keyword: {}", s)),
        }
    }
}

impl SpecialKeywords {
    pub fn is_special_keyword(text: &str) -> bool {
        SpecialKeywords::from_str(text).is_ok()
    }
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Row {
    pub value: String,
    pub created_at: String,
}

impl Row {
    fn new(value: String) -> Self {
        Self {
            value,
            created_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs()
                .to_string(),
        }
    }
}

impl Display for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "value: {}\n, created_at: {}\n",
            self.value, self.created_at
        )
    }
}

pub type Entry = HashMap<String, Row>;

#[derive(Debug, Deserialize)]
pub struct Database {
    #[serde(flatten)]
    pub data: Entry,
}

static DATABASE: OnceLock<RwLock<Database>> = OnceLock::new();

impl Database {
    pub fn init() {
        let db_filepath = "database/db.json";
        let file = File::open(db_filepath).expect("DB should exist at path");

        let reader = BufReader::new(file);

        let entry: Entry = serde_json::from_reader(reader).expect("Should serealize json");

        DATABASE
            .set(RwLock::new(Database { data: entry }))
            .expect("Database alreade initialized");
    }

    pub fn get(key: &str) -> Option<Row> {
        let db = DATABASE.get().expect("Database not initialized");

        let db = db.read().unwrap();

        let row = db.data.get(key).cloned();
        row
    }

    pub fn set(key: &str, value: &str) -> bool {
        let db: &RwLock<Database> = DATABASE.get().expect("Database not initiated");

        let mut db = db.write().unwrap();
        let entry_exists: bool = db.data.get(key).is_some();

        if !entry_exists {
            let row: Row = Row::new(value.to_string());
            db.data.insert(key.to_string(), row);

            thread::spawn(|| {
                Database::sync_to_file();
            });

            return true;
        }

        return false;
    }

    pub fn delete(key: &str) -> bool {
        let db: &RwLock<Database> = DATABASE.get().expect("Database not initiated");

        let mut db = db.write().unwrap();
        let entry_exists: bool = db.data.get(key).is_some();

        let is_special_keyword = SpecialKeywords::is_special_keyword(key);

        if is_special_keyword {
            db.data.clear();

            thread::spawn(|| {
                Database::sync_to_file();
            });

            return true;
        }

        if entry_exists {
            db.data.remove_entry(key);

            thread::spawn(|| {
                Database::sync_to_file();
            });

            return true;
        }

        return false;
    }

    fn sync_to_file() {
        let db_filepath = "database/db.json";

        let db: &RwLock<Database> = DATABASE.get().expect("Database not initiated");

        let db: std::sync::RwLockReadGuard<'_, Database> = db.read().unwrap();

        let data: &HashMap<String, Row> = &db.data;
        let data_json = serde_json::to_string_pretty(data).expect("Failed to sereilize data");

        {
            let mut options = OpenOptions::new();

            let mut file = options
                .write(true)
                .truncate(true)
                .open(db_filepath)
                .expect("File should exist at path");

            file.write_all(data_json.as_bytes())
                .expect("Failed to write to file");
        }
    }
}
