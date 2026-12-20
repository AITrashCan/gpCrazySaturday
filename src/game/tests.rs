use std::fs;
use std::path::PathBuf;

use chrono::{NaiveDate, NaiveDateTime};

use super::player::StatsSortField;
use super::*;
use crate::export;
use crate::fixed_participants::{FixedParticipant, FixedParticipantManager};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gp_crazy_saturday_test_{}_{}",
        std::process::id(),
        tag
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn id_of(game: &Game, name: &str) -> PlayerId {
    game.players
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.id)
        .unwrap_or_else(|| panic!("missing player {name}"))
}

fn names_of(game: &Game, ids: &[PlayerId]) -> Vec<String> {
    ids.iter()
        .filter_map(|id| game.player(*id))
        .map(|p| p.name.clone())
        .collect()
}

#[allow(clippy::type_complexity)]
fn build_game(
    players: &[(&str, i32)],
    tables: &[(i32, Option<&str>, Option<&str>, &[&str])],
    outside: &[&str],
    path: &std::path::Path,
) -> Game {
    let mut game = Game::with_state_file(path);
    for (i, (name, hp)) in players.iter().enumerate() {
        let id = (i + 1) as PlayerId;
        game.players.push(Player::new(id, *name, *hp));
    }
    game.next_player_id = (players.len() + 1) as PlayerId;

    for (tid, host, ch, waiting) in tables {
        let mut t = Table::new(*tid);
        t.host = host.map(|n| id_of(&game, n));
        t.challenger = ch.map(|n| id_of(&game, n));
        t.waiting = waiting.iter().map(|n| id_of(&game, n)).collect();
        if let Some(id) = t.host {
            game.set_position(id, format!("{tid}号台擂主"), Some(*tid));
        }
        if let Some(id) = t.challenger {
            game.set_position(id, format!("{tid}号台挑战者"), Some(*tid));
        }
        for id in &t.waiting {
            game.set_position(*id, format!("{tid}号台候补"), Some(*tid));
        }
        game.tables.push(t);
    }
    game.outside_waiting = outside.iter().map(|n| id_of(&game, n)).collect();
    let outside_ids = game.outside_waiting.clone();
    for id in outside_ids {
        game.set_position(id, "场外候补".to_string(), None);
    }
    game.table_priority = game.tables.iter().map(|t| t.table_id).collect();
    game.table_close_order = game.table_priority.iter().rev().copied().collect();
    game.initial_table_count = game.tables.len();
    game.game_name = "测试比赛".to_string();
    game.game_state = GameState::Running;
    game.save_state("初始状态");
    game
}

#[test]
fn start_game_distributes_players_and_saves_initial_state() {
    let dir = temp_dir("start");
    let mut game = Game::with_state_file(dir.join("game_states.json"));
    for i in 0..7 {
        assert!(game.add_player(&format!("P{i}"), 3));
    }
    assert!(!game.add_player("P0", 3));
    assert!(game.start_game(Some(vec![2, 3]), "周五赛"));
    assert_eq!(game.game_state, GameState::Running);
    assert_eq!(game.game_name, "周五赛");
    assert_eq!(game.tables.len(), 2);
    assert_eq!(game.tables[0].table_id, 2);
    assert_eq!(game.tables[1].table_id, 3);
    assert_eq!(game.table_priority, vec![2, 3]);
    assert_eq!(game.table_close_order, vec![3, 2]);

    // 7 人 2 桌：每桌 3 人，剩 1 人在场外候补
    for t in &game.tables {
        assert!(t.host.is_some());
        assert!(t.challenger.is_some());
        assert_eq!(t.waiting.len(), 1);
    }
    assert_eq!(game.outside_waiting.len(), 1);
    assert_eq!(game.get_state_count(), 1);
    assert_eq!(game.get_current_state_index(), 0);
    assert!(dir.join("game_states.json").exists());

    // 初始状态中每人位置与球台一致
    for p in &game.players {
        assert!(!p.position.is_empty());
    }
}

#[test]
fn start_game_requires_two_players() {
    let dir = temp_dir("start_min");
    let mut game = Game::with_state_file(dir.join("s.json"));
    game.add_player("A", 2);
    assert!(!game.start_game(Some(vec![2]), "x"));
    assert_eq!(game.game_state, GameState::Setup);
    assert_eq!(game.calculate_required_tables(6), 1);
    assert_eq!(game.calculate_required_tables(7), 2);
    assert_eq!(game.calculate_required_tables(32), 9);
}

#[test]
fn eliminate_challenger_alive_rotates_correctly() {
    let dir = temp_dir("elim_ch_alive");
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2), ("D", 2), ("E", 2)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D", "E"],
        &dir.join("states.json"),
    );

    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    assert_eq!(game.game_state, GameState::Running);

    let a = id_of(&game, "A");
    let c = id_of(&game, "C");
    let d = id_of(&game, "D");
    let e = id_of(&game, "E");

    let t = game.get_table_by_id(2).unwrap();
    assert_eq!(t.host, Some(a));
    assert_eq!(t.challenger, Some(c));
    assert_eq!(t.waiting, vec![d]);
    assert_eq!(game.outside_waiting, vec![e, b]);
    assert_eq!(game.eliminated.len(), 0);

    let pb = game.player(b).unwrap();
    assert_eq!(pb.current_lives, 1);
    assert_eq!(pb.losses, 1);
    assert_eq!(pb.position, "场外候补");
    assert_eq!(pb.table_id, None);

    let pa = game.player(a).unwrap();
    assert_eq!(pa.wins, 1);
    assert_eq!(pa.max_streak, 1);
    assert_eq!(pa.streak, 1);

    assert_eq!(game.match_records.len(), 2);
    assert_eq!(game.match_records[0].result, "胜者");
    assert_eq!(game.match_records[0].player_name, "A");
    assert_eq!(game.match_records[0].role, "擂主");
    assert_eq!(game.match_records[1].result, "失败者");
    assert_eq!(game.match_records[1].player_name, "B");
    assert_eq!(game.match_records[1].role, "挑战者");

    assert_eq!(game.get_state_count(), 2);
    assert_eq!(game.get_state_description(1), "2号台: B 判负离场");
}

#[test]
fn eliminate_challenger_at_zero_goes_to_eliminated() {
    let dir = temp_dir("elim_ch_dead");
    let mut game = build_game(
        &[("A", 2), ("B", 1), ("C", 2), ("D", 2), ("E", 2)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D", "E"],
        &dir.join("states.json"),
    );
    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    assert_eq!(game.player(b).unwrap().current_lives, 0);
    assert_eq!(game.eliminated, vec![b]);
    assert_eq!(game.outside_waiting, vec![id_of(&game, "E")]);
    let t = game.get_table_by_id(2).unwrap();
    assert_eq!(t.challenger, Some(id_of(&game, "C")));
    assert_eq!(t.waiting, vec![id_of(&game, "D")]);
    assert_eq!(game.player(b).unwrap().position, "已淘汰");
}

#[test]
fn eliminate_host_promotes_challenger_and_fills_waiting() {
    let dir = temp_dir("elim_host");
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2), ("D", 2)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &dir.join("states.json"),
    );
    let a = id_of(&game, "A");
    assert!(game.eliminate_player(a, 2));

    let t = game.get_table_by_id(2).unwrap();
    assert_eq!(t.host, Some(id_of(&game, "B")));
    assert_eq!(t.challenger, Some(id_of(&game, "C")));
    assert_eq!(t.waiting, vec![id_of(&game, "D")]);
    assert_eq!(game.outside_waiting, vec![a]);
    assert!(game.player(id_of(&game, "B")).unwrap().wins == 1);
    assert_eq!(game.match_records[0].player_name, "B");
    assert_eq!(game.match_records[0].role, "挑战者");
    assert_eq!(game.match_records[1].role, "擂主");
}

#[test]
fn manual_close_table_marks_then_closes_after_match_ends() {
    let dir = temp_dir("close");
    let mut game = build_game(
        &[
            ("A", 2),
            ("B", 2),
            ("C", 2),
            ("D", 2),
            ("E", 2),
            ("F", 2),
            ("G", 2),
        ],
        &[
            (2, Some("A"), Some("B"), &["C"]),
            (3, Some("E"), Some("F"), &["G"]),
        ],
        &["D"],
        &dir.join("states.json"),
    );

    assert!(game.manual_close_table(2));
    assert!(game.tables_to_close.contains(&2));
    assert!(game.closing_tables.contains(&2));
    assert!(game.get_table_by_id(2).unwrap().active);

    // 标记后不可重复撤台
    assert!(!game.manual_close_table(2));

    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    // 撤台中的球台不补候补：C 成为挑战者，不再有候补
    {
        let t = game.get_table_by_id(2).unwrap();
        assert_eq!(t.challenger, Some(id_of(&game, "C")));
        assert!(t.waiting.is_empty());
        assert!(t.active);
    }
    assert_eq!(game.outside_waiting, vec![id_of(&game, "D"), b]);

    // 再判挑战者 C 失一命：此时无挑战者/无候补，球台最终关闭，擂主 A 随同离场
    let c = id_of(&game, "C");
    assert!(game.eliminate_player(c, 2));
    let t = game.get_table_by_id(2).unwrap();
    assert!(!t.active);
    assert!(t.host.is_none());
    assert!(t.challenger.is_none());
    assert!(!game.tables_to_close.contains(&2));
    assert!(game.outside_waiting.contains(&id_of(&game, "A")));
    assert!(!game.pending_table_closures.is_empty());
    assert_eq!(game.get_active_tables_count(), 1);
}

#[test]
fn last_active_table_cannot_be_closed() {
    let dir = temp_dir("close_last");
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &dir.join("states.json"),
    );
    assert!(!game.manual_close_table(2));
    assert!(game.tables_to_close.is_empty());
}

#[test]
fn marked_table_with_two_players_finalizes_when_one_remains_on_next_elimination() {
    let dir = temp_dir("close_after");
    let mut game = build_game(
        &[("A", 2), ("B", 1), ("E", 2), ("F", 2), ("G", 2)],
        &[
            (2, Some("A"), Some("B"), &[]),
            (3, Some("E"), Some("F"), &["G"]),
        ],
        &[],
        &dir.join("states.json"),
    );
    assert!(game.manual_close_table(2));
    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    // 败者淘汰，擂主无人可战，球台关闭且擂主进场外候补
    assert!(!game.get_table_by_id(2).unwrap().active);
    assert_eq!(game.eliminated, vec![b]);
    assert_eq!(game.outside_waiting, vec![id_of(&game, "A")]);
}

#[test]
fn player_quit_from_each_position() {
    // 赛中选手弃赛
    let dir = temp_dir("quit_table");
    let mut game = build_game(
        &[("A", 2), ("B", 3), ("C", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &dir.join("states.json"),
    );
    let b = id_of(&game, "B");
    assert!(game.player_quit(b));
    assert_eq!(game.player(b).unwrap().current_lives, 0);
    assert!(game.eliminated.contains(&b));
    let t = game.get_table_by_id(2).unwrap();
    assert_eq!(t.host, Some(id_of(&game, "A")));
    assert_eq!(t.challenger, Some(id_of(&game, "C")));
    assert_eq!(game.player(id_of(&game, "A")).unwrap().wins, 1);
    assert_eq!(game.match_records.len(), 2);
    assert_eq!(game.get_state_description(1), "弃赛: B HP 3→0");
    // 已淘汰选手不能再次弃赛
    assert!(!game.player_quit(b));

    // 球台候补弃赛
    let dir = temp_dir("quit_waiting");
    let mut game = build_game(
        &[("A", 3), ("B", 3), ("C", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &dir.join("states.json"),
    );
    let c = id_of(&game, "C");
    assert!(game.player_quit(c));
    assert_eq!(game.eliminated, vec![c]);
    let t = game.get_table_by_id(2).unwrap();
    assert_eq!(t.waiting, vec![id_of(&game, "D")]);
    assert!(game.outside_waiting.is_empty());

    // 场外候补弃赛
    let dir = temp_dir("quit_outside");
    let mut game = build_game(
        &[("A", 3), ("B", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &[])],
        &["D"],
        &dir.join("states.json"),
    );
    let d = id_of(&game, "D");
    assert!(game.player_quit(d));
    assert_eq!(game.eliminated, vec![d]);
    assert!(game.outside_waiting.is_empty());
}

#[test]
fn add_challenger_and_destiny_change() {
    let dir = temp_dir("join_destiny");
    let mut game = build_game(
        &[("A", 3), ("B", 3)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &dir.join("states.json"),
    );

    let new_id = game.add_challenger("新选手", 4).unwrap();
    assert_eq!(game.outside_waiting, vec![new_id]);
    assert_eq!(game.player(new_id).unwrap().current_lives, 4);
    assert_eq!(game.get_state_description(1), "挑战者加入: 新选手(HP:4)");
    assert!(game.add_challenger("A", 2).is_err());

    let b = id_of(&game, "B");
    assert!(game.destiny_change(b, 1).is_ok());
    assert_eq!(game.player(b).unwrap().current_lives, 1);
    assert!(game.destiny_change(b, 1).is_err());
    assert!(game.destiny_change(b, 4).is_err());
    assert!(game.destiny_change(b, 0).is_err());
    assert_eq!(game.get_state_description(2), "逆天改命: B HP 3→1");
}

#[test]
fn state_history_restore_truncates_and_persists_python_compatible_json() {
    let dir = temp_dir("history");
    let path = dir.join("game_states.json");
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &path,
    );
    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    assert_eq!(game.get_state_count(), 2);

    // 回退到初始状态
    assert!(game.restore_state(0));
    assert_eq!(game.player(id_of(&game, "B")).unwrap().current_lives, 2);
    assert_eq!(game.outside_waiting, vec![id_of(&game, "C")]);
    assert_eq!(game.match_records.len(), 0);

    // 前进
    assert!(game.restore_state(1));
    assert_eq!(game.player(id_of(&game, "B")).unwrap().current_lives, 1);

    // 回到初始状态后做新操作，后续历史被截断
    assert!(game.restore_state(0));
    let a = id_of(&game, "A");
    assert!(game.eliminate_player(a, 2));
    assert_eq!(game.get_state_count(), 2);
    assert!(game.get_state_description(1).contains("A 判负离场"));

    // JSON 结构与原版字段兼容
    let raw: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert!(raw.get("state_history").unwrap().is_array());
    assert!(raw.get("current_state_index").is_some());
    assert!(raw.get("max_states").is_some());
    let snap = &raw["state_history"][0];
    for key in [
        "description",
        "timestamp",
        "players",
        "tables",
        "outside_waiting",
        "eliminated",
        "game_state",
        "winner",
        "tables_to_close",
        "closing_tables",
        "leftover_tables_queue",
        "match_records",
        "initial_table_count",
        "game_name",
        "table_priority",
        "table_close_order",
    ] {
        assert!(snap.get(key).is_some(), "missing key {key}");
    }
    assert_eq!(snap["game_state"], "running");
    assert!(snap["players"].get("A").is_some());
    assert!(snap["tables"].get("2").is_some());

    // 从文件重新加载
    let mut loaded = Game::with_state_file(&path);
    assert!(loaded.load_states_from_file());
    assert_eq!(loaded.game_state, GameState::Running);
    assert_eq!(loaded.get_state_count(), 2);
    assert_eq!(loaded.get_current_state_index(), 1);
    assert_eq!(loaded.players.len(), 3);
    assert!(loaded.player(id_of(&loaded, "A")).unwrap().current_lives == 1);

    // 损坏文件返回 false
    let bad = dir.join("bad.json");
    fs::write(&bad, "{not json").unwrap();
    let mut bad_game = Game::with_state_file(&bad);
    assert!(!bad_game.load_states_from_file());
    let mut missing = Game::with_state_file(dir.join("missing.json"));
    assert!(!missing.load_states_from_file());
}

#[test]
fn finish_detection_sets_winner_when_one_player_remains() {
    let dir = temp_dir("finish");
    let mut game = build_game(
        &[("A", 2), ("B", 1)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &dir.join("states.json"),
    );
    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    assert_eq!(game.game_state, GameState::Finished);
    assert_eq!(game.winner, Some(id_of(&game, "A")));
    assert_eq!(game.get_remaining_players_count(), 1);

    // 导致比赛结束的操作同样保存快照，且快照记录 finished 与冠军
    let last = game.state_history.last().unwrap();
    assert_eq!(last.game_state, "finished");
    assert_eq!(last.winner.as_deref(), Some("A"));
    let path = dir.join("states.json");
    let reloaded = super::snapshot::GameStatesFile::load(&path).unwrap();
    let saved_last = reloaded.state_history.last().unwrap();
    assert_eq!(saved_last.game_state, "finished");
    assert_eq!(saved_last.winner.as_deref(), Some("A"));
}

#[test]
fn finish_detection_after_quit_persists_finished_state() {
    let dir = temp_dir("finish_quit");
    let path = dir.join("states.json");
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &path,
    );
    let b = id_of(&game, "B");
    assert!(game.player_quit(b));
    assert_eq!(game.game_state, GameState::Finished);
    assert_eq!(game.winner, Some(id_of(&game, "A")));
    let last = game.state_history.last().unwrap();
    assert_eq!(last.game_state, "finished");
    assert_eq!(last.winner.as_deref(), Some("A"));
    let reloaded = super::snapshot::GameStatesFile::load(&path).unwrap();
    let saved_last = reloaded.state_history.last().unwrap();
    assert_eq!(saved_last.game_state, "finished");
    assert_eq!(saved_last.winner.as_deref(), Some("A"));
}

#[test]
fn stats_sorting_and_win_rate_text() {
    let mut players = vec![
        Player::new(1, "A", 2),
        Player::new(2, "B", 2),
        Player::new(3, "C", 2),
    ];
    players[0].wins = 3;
    players[0].losses = 0;
    players[0].streak = 1;
    players[0].max_streak = 3;
    players[1].wins = 1;
    players[1].losses = 2;
    players[1].max_streak = 1;
    players[2].wins = 2;
    players[2].losses = 1;
    players[2].streak = 2;
    players[2].max_streak = 2;

    assert_eq!(
        sorted_player_ids(&players, StatsSortField::MaxStreak, true),
        vec![1, 3, 2]
    );
    assert_eq!(
        sorted_player_ids(&players, StatsSortField::Wins, false),
        vec![2, 3, 1]
    );
    assert_eq!(players[1].win_rate_text(), "33%");
    assert_eq!(players[2].win_rate_text(), "67%");
    assert_eq!(players[0].win_rate_text(), "100%");
}

#[test]
fn csv_exports_match_original_format() {
    let dir = temp_dir("csv");
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &dir.join("states.json"),
    );
    let now = NaiveDate::from_ymd_opt(2026, 12, 20)
        .unwrap()
        .and_hms_opt(17, 30, 25)
        .unwrap();
    let name = export::export_match_records(&game, &now, &dir).unwrap();
    assert_eq!(name, "比赛对局详情_20261220_173025.csv");
    let bytes = fs::read(dir.join(&name)).unwrap();
    assert_eq!(&bytes[0..3], b"\xEF\xBB\xBF");
    let text = String::from_utf8(bytes[3..].to_vec()).unwrap();
    assert!(text.starts_with("桌号,时间,胜者,负者"));
    assert!(text.contains("暂无对局记录"));

    let b = id_of(&game, "B");
    assert!(game.eliminate_player(b, 2));
    let name = export::export_match_records(&game, &now, &dir).unwrap();
    let text = String::from_utf8(fs::read(dir.join(&name)).unwrap()[3..].to_vec()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[1].starts_with("2,"));
    assert!(lines[1].contains(",A,B"));

    let stats =
        export::export_streak_stats(&game, StatsSortField::MaxStreak, true, &now, &dir).unwrap();
    assert_eq!(stats, "核心数据统计_20261220_173025.csv");
    let text = String::from_utf8(fs::read(dir.join(&stats)).unwrap()[3..].to_vec()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "排名,姓名,最大连胜,当前连胜,胜场数,负场数,胜率");
    assert_eq!(lines[1], "1,A,1,1,1,0,100%");
    assert_eq!(lines[2], "2,B,0,0,0,1,0%");
}

#[test]
fn fixed_participants_crud_and_persistence() {
    let dir = temp_dir("fixed");
    let path = dir.join("fixed_participants.json");
    let mut manager = FixedParticipantManager::new(&path);
    assert!(manager.add_participant(FixedParticipant::new("张三", "123", "a@b.c", "地址", 3)));
    assert!(!manager.add_participant(FixedParticipant::new("张三", "456", "", "", 2)));
    assert_eq!(manager.get_all_names(), vec!["张三".to_string()]);
    assert_eq!(manager.get_participant("张三").unwrap().initial_hp, 3);

    assert!(manager.update_participant(
        "张三",
        FixedParticipant::new("李四", "456", "x@y.z", "新地址", 5)
    ));
    assert!(manager.get_participant("张三").is_none());
    assert_eq!(manager.get_participant("李四").unwrap().initial_hp, 5);

    // 文件格式为姓名键对象
    let raw: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(raw["李四"]["contact"], "456");

    let reloaded = FixedParticipantManager::new(&path);
    assert_eq!(reloaded.get_all_names(), vec!["李四".to_string()]);
    let mut manager = reloaded;
    assert!(manager.delete_participant("李四"));
    assert!(!manager.delete_participant("李四"));
    assert!(manager.is_empty());
}

#[test]
fn python_style_state_fixture_loads() {
    let dir = temp_dir("python_fixture");
    let path = dir.join("game_states.json");
    let fixture = r#"{
      "state_history": [
        {
          "description": "初始状态",
          "timestamp": 1,
          "players": {
            "甲": {"name": "甲", "initial_lives": 2, "current_lives": 2, "position": "2号台擂主", "table_id": 2, "wins": 0, "losses": 0, "streak": 0, "max_streak": 0},
            "乙": {"name": "乙", "initial_lives": 3, "current_lives": 2, "position": "场外候补", "table_id": null, "wins": 1, "losses": 1, "streak": 1, "max_streak": 1},
            "丙": {"name": "丙", "initial_lives": 2, "current_lives": 0, "position": "已淘汰", "table_id": null, "wins": 0, "losses": 2, "streak": 0, "max_streak": 0}
          },
          "tables": {
            "2": {"table_id": 2, "host": "甲", "challenger": null, "waiting": [], "active": true}
          },
          "outside_waiting": ["乙"],
          "eliminated": ["丙"],
          "game_state": "running",
          "winner": null,
          "tables_to_close": {"2": true},
          "closing_tables": {"2": true},
          "leftover_tables_queue": [],
          "match_records": [
            {"table_id": 2, "player_name": "乙", "role": "挑战者", "result": "胜者", "start_time": "2026-03-18T10:00:00.123456", "end_time": "2026-03-18T10:05:00.123456"}
          ],
          "initial_table_count": 1,
          "game_name": "旧数据",
          "table_priority": [2],
          "table_close_order": [2]
        }
      ],
      "current_state_index": 0,
      "max_states": 10000
    }"#;
    fs::write(&path, fixture).unwrap();

    let mut game = Game::with_state_file(&path);
    assert!(game.load_states_from_file());
    assert_eq!(game.game_name, "旧数据");
    assert_eq!(game.players.len(), 3);
    assert_eq!(game.outside_waiting.len(), 1);
    assert_eq!(names_of(&game, &game.outside_waiting), vec!["乙"]);
    assert_eq!(game.eliminated.len(), 1);
    assert!(game.tables_to_close.contains(&2));
    let t = game.get_table_by_id(2).unwrap();
    assert_eq!(names_of(&game, &[t.host.unwrap()]), vec!["甲"]);
    assert_eq!(game.match_records.len(), 1);
    let dt: NaiveDateTime = game.match_records[0].start_time;
    assert_eq!(dt.format("%H:%M:%S").to_string(), "10:00:00");
}
