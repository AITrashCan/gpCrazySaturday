use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

use crate::game::Game;
use crate::game::player::{PlayerId, StatsSortField};

fn timestamp_for_filename(now: &NaiveDateTime) -> String {
    now.format("%Y%m%d_%H%M%S").to_string()
}

fn write_csv_with_bom(path: &Path, rows: &[Vec<String>]) -> Result<(), String> {
    let mut buffer = Vec::new();
    buffer.extend_from_slice(b"\xEF\xBB\xBF");
    {
        let mut writer = csv::Writer::from_writer(&mut buffer);
        for row in rows {
            writer
                .write_record(row)
                .map_err(|error| error.to_string())?;
        }
        writer.flush().map_err(|error| error.to_string())?;
    }
    std::fs::write(path, buffer).map_err(|error| error.to_string())
}

/// 导出比赛对局详情 CSV。返回生成的文件名。
pub fn export_match_records(
    game: &Game,
    now: &NaiveDateTime,
    directory: &Path,
) -> Result<String, String> {
    let filename = format!("比赛对局详情_{}.csv", timestamp_for_filename(now));
    let path = directory.join(&filename);

    let mut rows: Vec<Vec<String>> = Vec::new();
    rows.push(vec![
        "桌号".to_string(),
        "时间".to_string(),
        "胜者".to_string(),
        "负者".to_string(),
    ]);

    if game.match_records.is_empty() {
        rows.push(vec![
            String::new(),
            String::new(),
            "暂无对局记录".to_string(),
            String::new(),
        ]);
    } else {
        let mut record_index = 0;
        while record_index < game.match_records.len() {
            let winner_record = &game.match_records[record_index];
            let loser_name = game
                .match_records
                .get(record_index + 1)
                .map(|record| record.player_name.clone())
                .unwrap_or_default();
            rows.push(vec![
                winner_record.table_id.to_string(),
                winner_record
                    .start_time
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
                winner_record.player_name.clone(),
                loser_name,
            ]);
            record_index += 2;
        }
    }

    write_csv_with_bom(&path, &rows)?;
    Ok(filename)
}

/// 导出核心数据统计 CSV。返回生成的文件名。
pub fn export_streak_stats(
    game: &Game,
    sort_field: StatsSortField,
    reverse: bool,
    now: &NaiveDateTime,
    directory: &Path,
) -> Result<String, String> {
    let sorted_ids = game.sorted_player_ids(sort_field, reverse);
    export_streak_stats_with_ids(game, &sorted_ids, now, directory)
}

/// 按指定选手顺序导出核心数据统计 CSV，供结算页等使用自定义排名的场景调用。
pub fn export_streak_stats_with_ids(
    game: &Game,
    sorted_ids: &[PlayerId],
    now: &NaiveDateTime,
    directory: &Path,
) -> Result<String, String> {
    let filename = format!("核心数据统计_{}.csv", timestamp_for_filename(now));
    let path = directory.join(&filename);

    let mut rows: Vec<Vec<String>> = Vec::new();
    rows.push(vec![
        "排名".to_string(),
        "姓名".to_string(),
        "最大连胜".to_string(),
        "当前连胜".to_string(),
        "胜场数".to_string(),
        "负场数".to_string(),
        "胜率".to_string(),
    ]);

    if game.players.is_empty() {
        rows.push(vec![
            String::new(),
            "暂无选手".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ]);
    } else {
        for (index, player_id) in sorted_ids.iter().enumerate() {
            if let Some(player) = game.player(*player_id) {
                rows.push(vec![
                    (index + 1).to_string(),
                    player.name.clone(),
                    player.max_streak.to_string(),
                    player.streak.to_string(),
                    player.wins.to_string(),
                    player.losses.to_string(),
                    player.win_rate_text(),
                ]);
            }
        }
    }

    write_csv_with_bom(&path, &rows)?;
    Ok(filename)
}

/// 获取默认导出目录（当前工作目录）。
pub fn current_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|error| {
        eprintln!("获取当前工作目录失败，回退到 .: {error}");
        PathBuf::from(".")
    })
}
