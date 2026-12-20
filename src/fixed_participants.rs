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
        let data = match std::fs::read_to_string(path) {
            Ok(data) => data,
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("读取固定参赛选手文件失败: {error}");
                }
                self.participants = IndexMap::new();
                return;
            }
        };
        match serde_json::from_str::<IndexMap<String, FixedParticipant>>(&data) {
            Ok(participants) => self.participants = participants,
            Err(error) => {
                eprintln!("加载固定参赛选手失败: {error}");
                self.participants = IndexMap::new();
            }
        }
    }

    /// 先落盘再替换内存数据，保证磁盘写入失败时内存状态不会与文件不一致。
    fn commit(&mut self, updated: IndexMap<String, FixedParticipant>) -> Result<(), String> {
        save_participants(&updated, &self.filename)
            .map_err(|error| format!("保存固定参赛选手失败：{error}"))?;
        self.participants = updated;
        Ok(())
    }

    pub fn add_participant(&mut self, participant: FixedParticipant) -> Result<(), String> {
        if self.participants.contains_key(&participant.name) {
            return Err(format!("选手'{}'已存在！", participant.name));
        }
        let mut updated = self.participants.clone();
        updated.insert(participant.name.clone(), participant);
        self.commit(updated)
    }

    pub fn update_participant(
        &mut self,
        old_name: &str,
        participant: FixedParticipant,
    ) -> Result<(), String> {
        if !self.participants.contains_key(old_name) {
            return Err(format!("未找到固定参赛选手'{old_name}'！"));
        }
        if old_name != participant.name && self.participants.contains_key(&participant.name) {
            return Err(format!("选手'{}'已存在！", participant.name));
        }
        let mut updated = self.participants.clone();
        updated.shift_remove(old_name);
        updated.insert(participant.name.clone(), participant);
        self.commit(updated)
    }

    pub fn delete_participant(&mut self, name: &str) -> Result<(), String> {
        if !self.participants.contains_key(name) {
            return Err(format!("未找到固定参赛选手'{name}'！"));
        }
        let mut updated = self.participants.clone();
        updated.shift_remove(name);
        self.commit(updated)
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
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    std::fs::write(path, data)
}
