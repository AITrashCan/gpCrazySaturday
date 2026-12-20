use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

pub const DEFAULT_FIXED_FILE: &str = "fixed_participants.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedParticipant {
    pub name: String,
    #[serde(default)]
    pub contact: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub address: String,
    #[serde(default = "default_initial_hp")]
    pub initial_hp: i32,
}

fn default_initial_hp() -> i32 {
    2
}

impl FixedParticipant {
    pub fn new(
        name: impl Into<String>,
        contact: impl Into<String>,
        email: impl Into<String>,
        address: impl Into<String>,
        initial_hp: i32,
    ) -> Self {
        Self {
            name: name.into(),
            contact: contact.into(),
            email: email.into(),
            address: address.into(),
            initial_hp,
        }
    }
}

/// 固定参赛选手管理。每次变更立即写入 JSON 文件。
pub struct FixedParticipantManager {
    filename: PathBuf,
    participants: IndexMap<String, FixedParticipant>,
}

impl FixedParticipantManager {
    pub fn new(filename: impl Into<PathBuf>) -> Self {
        let mut manager = Self {
            filename: filename.into(),
            participants: IndexMap::new(),
        };
        manager.load();
        manager
    }

    pub fn default_file() -> Self {
        Self::new(DEFAULT_FIXED_FILE)
    }

    pub fn load(&mut self) {
        let path = &self.filename;
        let Ok(data) = std::fs::read_to_string(path) else {
            self.participants = IndexMap::new();
            return;
        };
        match serde_json::from_str::<IndexMap<String, FixedParticipant>>(&data) {
            Ok(map) => self.participants = map,
            Err(err) => {
                eprintln!("加载固定参赛选手失败: {err}");
                self.participants = IndexMap::new();
            }
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        save_participants(&self.participants, &self.filename)
    }

    pub fn add_participant(&mut self, participant: FixedParticipant) -> bool {
        if self.participants.contains_key(&participant.name) {
            return false;
        }
        self.participants
            .insert(participant.name.clone(), participant);
        if let Err(err) = self.save() {
            eprintln!("保存固定参赛选手失败: {err}");
        }
        true
    }

    pub fn update_participant(&mut self, old_name: &str, participant: FixedParticipant) -> bool {
        if !self.participants.contains_key(old_name) {
            return false;
        }
        if old_name != participant.name && self.participants.contains_key(&participant.name) {
            return false;
        }
        self.participants.shift_remove(old_name);
        self.participants
            .insert(participant.name.clone(), participant);
        if let Err(err) = self.save() {
            eprintln!("保存固定参赛选手失败: {err}");
        }
        true
    }

    pub fn delete_participant(&mut self, name: &str) -> bool {
        if self.participants.shift_remove(name).is_some() {
            if let Err(err) = self.save() {
                eprintln!("保存固定参赛选手失败: {err}");
            }
            true
        } else {
            false
        }
    }

    pub fn get_participant(&self, name: &str) -> Option<&FixedParticipant> {
        self.participants.get(name)
    }

    pub fn get_all_participants(&self) -> Vec<FixedParticipant> {
        self.participants.values().cloned().collect()
    }

    pub fn get_all_names(&self) -> Vec<String> {
        self.participants.keys().cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.participants.is_empty()
    }
}

fn save_participants(
    participants: &IndexMap<String, FixedParticipant>,
    path: &Path,
) -> std::io::Result<()> {
    let data = serde_json::to_string_pretty(participants)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, data)
}
