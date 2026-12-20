use std::collections::BTreeMap;
use std::path::Path;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::player::PlayerSnapshot;
use super::record::MatchRecordSnapshot;
use super::table::TableSnapshot;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub description: String,
    #[serde(default)]
    pub timestamp: u64,
    pub players: IndexMap<String, PlayerSnapshot>,
    pub tables: BTreeMap<i32, TableSnapshot>,
    #[serde(default)]
    pub outside_waiting: Vec<String>,
    #[serde(default)]
    pub eliminated: Vec<String>,
    #[serde(default)]
    pub game_state: String,
    #[serde(default)]
    pub winner: Option<String>,
    #[serde(default)]
    pub tables_to_close: BTreeMap<i32, bool>,
    #[serde(default)]
    pub closing_tables: BTreeMap<i32, bool>,
    #[serde(default)]
    pub leftover_tables_queue: Vec<i32>,
    #[serde(default)]
    pub match_records: Vec<MatchRecordSnapshot>,
    #[serde(default = "default_initial_table_count")]
    pub initial_table_count: usize,
    #[serde(default)]
    pub game_name: String,
    #[serde(default = "default_table_priority")]
    pub table_priority: Vec<i32>,
    #[serde(default = "default_table_close_order")]
    pub table_close_order: Vec<i32>,
}

pub fn default_initial_table_count() -> usize {
    9
}

pub fn default_table_priority() -> Vec<i32> {
    vec![2, 3, 4, 5, 6, 7, 8, 9, 1]
}

pub fn default_table_close_order() -> Vec<i32> {
    vec![1, 9, 8, 7, 6, 5, 4, 3, 2]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameStatesFile {
    #[serde(default)]
    pub state_history: Vec<GameSnapshot>,
    #[serde(default = "default_current_state_index")]
    pub current_state_index: i64,
    #[serde(default = "default_max_states")]
    pub max_states: usize,
}

fn default_current_state_index() -> i64 {
    -1
}

fn default_max_states() -> usize {
    10_000
}

impl GameStatesFile {
    pub fn from_state(
        state_history: &[GameSnapshot],
        current_state_index: i64,
        max_states: usize,
    ) -> Self {
        Self {
            state_history: state_history.to_vec(),
            current_state_index,
            max_states,
        }
    }

    pub fn load(path: &Path) -> Option<Self> {
        let data = match std::fs::read_to_string(path) {
            Ok(data) => data,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Err(error) => {
                eprintln!("读取状态文件失败 {}: {error}", path.display());
                return None;
            }
        };
        match serde_json::from_str(&data) {
            Ok(file) => Some(file),
            Err(error) => {
                eprintln!("解析状态文件失败 {}: {error}", path.display());
                None
            }
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let data = serde_json::to_string_pretty(self)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        std::fs::write(path, data)
    }
}
