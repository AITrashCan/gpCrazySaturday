use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, anyhow};
use chrono::{NaiveDate, NaiveDateTime};

use super::player::StatsSortField;
use super::*;
use crate::export;
use crate::fixed_participants::{FixedParticipant, FixedParticipantManager};

fn temp_dir(tag: &str) -> Result<PathBuf> {
    let directory = std::env::temp_dir().join(format!(
        "gp_crazy_saturday_test_{}_{}",
        std::process::id(),
        tag
    ));
    if let Err(error) = fs::remove_dir_all(&directory)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("清理测试目录失败: {error}");
    }
    fs::create_dir_all(&directory)?;
    Ok(directory)
}

fn id_of(game: &Game, name: &str) -> Result<PlayerId> {
    game.players
        .iter()
        .find(|player| player.name == name)
        .map(|player| player.id)
        .ok_or_else(|| anyhow!("missing player {name}"))
}

fn names_of(game: &Game, ids: &[PlayerId]) -> Vec<String> {
    ids.iter()
        .filter_map(|player_id| game.player(*player_id))
        .map(|player| player.name.clone())
        .collect()
}

#[allow(clippy::type_complexity)]
fn build_game(
    players: &[(&str, i32)],
    tables: &[(i32, Option<&str>, Option<&str>, &[&str])],
    outside_waiting: &[&str],
    path: &Path,
) -> Result<Game> {
    let mut game = Game::with_state_file(path);
    for (index, (name, hp)) in players.iter().enumerate() {
        let player_id = (index + 1) as PlayerId;
        game.players.push(Player::new(player_id, *name, *hp));
    }
    game.next_player_id = (players.len() + 1) as PlayerId;

    for (table_id, host, challenger, waiting) in tables {
        let mut table = Table::new(*table_id);
        table.host = match host {
            Some(name) => Some(id_of(&game, name)?),
            None => None,
        };
        table.challenger = match challenger {
            Some(name) => Some(id_of(&game, name)?),
            None => None,
        };
        table.waiting = waiting
            .iter()
            .map(|name| id_of(&game, name))
            .collect::<Result<Vec<_>>>()?;
        if let Some(player_id) = table.host {
            game.set_position(player_id, format!("{table_id}号台擂主"), Some(*table_id));
        }
        if let Some(player_id) = table.challenger {
            game.set_position(player_id, format!("{table_id}号台挑战者"), Some(*table_id));
        }
        for player_id in &table.waiting {
            game.set_position(*player_id, format!("{table_id}号台候补"), Some(*table_id));
        }
        game.tables.push(table);
    }
    game.outside_waiting = outside_waiting
        .iter()
        .map(|name| id_of(&game, name))
        .collect::<Result<Vec<_>>>()?;
    let outside_waiting_ids = game.outside_waiting.clone();
    for player_id in outside_waiting_ids {
        game.set_position(player_id, "场外候补".to_string(), None);
    }
    game.table_priority = game.tables.iter().map(|table| table.table_id).collect();
    game.table_close_order = game.table_priority.iter().rev().copied().collect();
    game.initial_table_count = game.tables.len();
    game.game_name = "测试比赛".to_string();
    game.game_state = GameState::Running;
    game.save_state("初始状态");
    Ok(game)
}

#[test]
fn start_game_distributes_players_and_saves_initial_state() -> Result<()> {
    let directory = temp_dir("start")?;
    let mut game = Game::with_state_file(directory.join("game_states.json"));
    for index in 0..7 {
        assert!(game.add_player(&format!("P{index}"), 3));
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
    for table in &game.tables {
        assert!(table.host.is_some());
        assert!(table.challenger.is_some());
        assert_eq!(table.waiting.len(), 1);
    }
    assert_eq!(game.outside_waiting.len(), 1);
    assert_eq!(game.get_state_count(), 1);
    assert_eq!(game.get_current_state_index(), 0);
    assert!(directory.join("game_states.json").exists());

    for player in &game.players {
        assert!(!player.position.is_empty());
    }
    Ok(())
}

#[test]
fn start_game_requires_two_players() -> Result<()> {
    let directory = temp_dir("start_min")?;
    let mut game = Game::with_state_file(directory.join("s.json"));
    game.add_player("A", 2);
    assert!(!game.start_game(Some(vec![2]), "x"));
    assert_eq!(game.game_state, GameState::Setup);
    assert_eq!(game.calculate_required_tables(6), 1);
    assert_eq!(game.calculate_required_tables(7), 2);
    assert_eq!(game.calculate_required_tables(32), 9);
    Ok(())
}

#[test]
fn eliminate_challenger_alive_rotates_correctly() -> Result<()> {
    let directory = temp_dir("elim_ch_alive")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2), ("D", 2), ("E", 2)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D", "E"],
        &directory.join("states.json"),
    )?;

    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    assert_eq!(game.game_state, GameState::Running);

    let player_a = id_of(&game, "A")?;
    let player_c = id_of(&game, "C")?;
    let player_d = id_of(&game, "D")?;
    let player_e = id_of(&game, "E")?;

    let table = game.get_table_by_id(2).context("table 2 missing")?;
    assert_eq!(table.host, Some(player_a));
    assert_eq!(table.challenger, Some(player_c));
    assert_eq!(table.waiting, vec![player_d]);
    assert_eq!(game.outside_waiting, vec![player_e, player_b]);
    assert_eq!(game.eliminated.len(), 0);

    let player_b_state = game.player(player_b).context("player B missing")?;
    assert_eq!(player_b_state.current_lives, 1);
    assert_eq!(player_b_state.losses, 1);
    assert_eq!(player_b_state.position, "场外候补");
    assert_eq!(player_b_state.table_id, None);

    let player_a_state = game.player(player_a).context("player A missing")?;
    assert_eq!(player_a_state.wins, 1);
    assert_eq!(player_a_state.max_streak, 1);
    assert_eq!(player_a_state.streak, 1);

    assert_eq!(game.match_records.len(), 2);
    assert_eq!(game.match_records[0].result, "胜者");
    assert_eq!(game.match_records[0].player_name, "A");
    assert_eq!(game.match_records[0].role, "擂主");
    assert_eq!(game.match_records[1].result, "失败者");
    assert_eq!(game.match_records[1].player_name, "B");
    assert_eq!(game.match_records[1].role, "挑战者");

    assert_eq!(game.get_state_count(), 2);
    assert_eq!(game.get_state_description(1), "2号台: B 判负离场");
    Ok(())
}

#[test]
fn eliminate_challenger_at_zero_goes_to_eliminated() -> Result<()> {
    let directory = temp_dir("elim_ch_dead")?;
    let mut game = build_game(
        &[("A", 2), ("B", 1), ("C", 2), ("D", 2), ("E", 2)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D", "E"],
        &directory.join("states.json"),
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    assert_eq!(
        game.player(player_b)
            .context("player B missing")?
            .current_lives,
        0
    );
    assert_eq!(game.eliminated, vec![player_b]);
    assert_eq!(game.outside_waiting, vec![id_of(&game, "E")?]);
    let table = game.get_table_by_id(2).context("table 2 missing")?;
    assert_eq!(table.challenger, Some(id_of(&game, "C")?));
    assert_eq!(table.waiting, vec![id_of(&game, "D")?]);
    assert_eq!(
        game.player(player_b).context("player B missing")?.position,
        "已淘汰"
    );
    Ok(())
}

#[test]
fn eliminate_host_promotes_challenger_and_fills_waiting() -> Result<()> {
    let directory = temp_dir("elim_host")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2), ("D", 2)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &directory.join("states.json"),
    )?;
    let player_a = id_of(&game, "A")?;
    assert!(game.eliminate_player(player_a, 2));

    let table = game.get_table_by_id(2).context("table 2 missing")?;
    assert_eq!(table.host, Some(id_of(&game, "B")?));
    assert_eq!(table.challenger, Some(id_of(&game, "C")?));
    assert_eq!(table.waiting, vec![id_of(&game, "D")?]);
    assert_eq!(game.outside_waiting, vec![player_a]);
    assert!(
        game.player(id_of(&game, "B")?)
            .context("player B missing")?
            .wins
            == 1
    );
    assert_eq!(game.match_records[0].player_name, "B");
    assert_eq!(game.match_records[0].role, "挑战者");
    assert_eq!(game.match_records[1].role, "擂主");
    Ok(())
}

#[test]
fn manual_close_table_marks_then_closes_after_match_ends() -> Result<()> {
    let directory = temp_dir("close")?;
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
        &directory.join("states.json"),
    )?;

    assert!(game.manual_close_table(2));
    assert!(game.tables_to_close.contains(&2));
    assert!(game.closing_tables.contains(&2));
    assert!(game.get_table_by_id(2).context("table 2 missing")?.active);

    assert!(!game.manual_close_table(2));

    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    // 撤台中的球台不补候补：C 成为挑战者，不再有候补
    {
        let table_after_first_elimination = game.get_table_by_id(2).context("table 2 missing")?;
        assert_eq!(
            table_after_first_elimination.challenger,
            Some(id_of(&game, "C")?)
        );
        assert!(table_after_first_elimination.waiting.is_empty());
        assert!(table_after_first_elimination.active);
    }
    assert_eq!(game.outside_waiting, vec![id_of(&game, "D")?, player_b]);

    // 再判挑战者 C 失一命：此时无挑战者/无候补，球台最终关闭，擂主 A 随同离场
    let player_c = id_of(&game, "C")?;
    assert!(game.eliminate_player(player_c, 2));
    let table_after_second_elimination = game.get_table_by_id(2).context("table 2 missing")?;
    assert!(!table_after_second_elimination.active);
    assert!(table_after_second_elimination.host.is_none());
    assert!(table_after_second_elimination.challenger.is_none());
    assert!(!game.tables_to_close.contains(&2));
    assert!(game.outside_waiting.contains(&id_of(&game, "A")?));
    assert!(!game.pending_table_closures.is_empty());
    assert_eq!(game.get_active_tables_count(), 1);
    Ok(())
}

#[test]
fn last_active_table_cannot_be_closed() -> Result<()> {
    let directory = temp_dir("close_last")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &directory.join("states.json"),
    )?;
    assert!(!game.manual_close_table(2));
    assert!(game.tables_to_close.is_empty());
    Ok(())
}

#[test]
fn marked_table_with_two_players_finalizes_when_one_remains_on_next_elimination() -> Result<()> {
    let directory = temp_dir("close_after")?;
    let mut game = build_game(
        &[("A", 2), ("B", 1), ("E", 2), ("F", 2), ("G", 2)],
        &[
            (2, Some("A"), Some("B"), &[]),
            (3, Some("E"), Some("F"), &["G"]),
        ],
        &[],
        &directory.join("states.json"),
    )?;
    assert!(game.manual_close_table(2));
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    // 败者淘汰，擂主无人可战，球台关闭且擂主进场外候补
    assert!(!game.get_table_by_id(2).context("table 2 missing")?.active);
    assert_eq!(game.eliminated, vec![player_b]);
    assert_eq!(game.outside_waiting, vec![id_of(&game, "A")?]);
    Ok(())
}

#[test]
fn player_quit_from_each_position() -> Result<()> {
    let table_directory = temp_dir("quit_table")?;
    let mut game = build_game(
        &[("A", 2), ("B", 3), ("C", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &table_directory.join("states.json"),
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.player_quit(player_b));
    assert_eq!(
        game.player(player_b)
            .context("player B missing")?
            .current_lives,
        0
    );
    assert!(game.eliminated.contains(&player_b));
    let table = game.get_table_by_id(2).context("table 2 missing")?;
    assert_eq!(table.host, Some(id_of(&game, "A")?));
    assert_eq!(table.challenger, Some(id_of(&game, "C")?));
    assert_eq!(
        game.player(id_of(&game, "A")?)
            .context("player A missing")?
            .wins,
        1
    );
    assert_eq!(game.match_records.len(), 2);
    assert_eq!(game.get_state_description(1), "弃赛: B HP 3→0");
    assert!(!game.player_quit(player_b));

    let waiting_directory = temp_dir("quit_waiting")?;
    let mut game = build_game(
        &[("A", 3), ("B", 3), ("C", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &waiting_directory.join("states.json"),
    )?;
    let player_c = id_of(&game, "C")?;
    assert!(game.player_quit(player_c));
    assert_eq!(game.eliminated, vec![player_c]);
    let table = game.get_table_by_id(2).context("table 2 missing")?;
    assert_eq!(table.waiting, vec![id_of(&game, "D")?]);
    assert!(game.outside_waiting.is_empty());

    let outside_directory = temp_dir("quit_outside")?;
    let mut game = build_game(
        &[("A", 3), ("B", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &[])],
        &["D"],
        &outside_directory.join("states.json"),
    )?;
    let player_d = id_of(&game, "D")?;
    assert!(game.player_quit(player_d));
    assert_eq!(game.eliminated, vec![player_d]);
    assert!(game.outside_waiting.is_empty());
    Ok(())
}

#[test]
fn finished_stats_ranking_orders_by_wins_then_losses_then_streak() -> Result<()> {
    let directory = temp_dir("finished_stats_rank")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2), ("D", 2)],
        &[(2, Some("A"), Some("B"), &["C", "D"])],
        &[],
        &directory.join("states.json"),
    )?;
    {
        let player_a = game.player_mut(id_of(&game, "A")?).context("A missing")?;
        player_a.wins = 2;
        player_a.losses = 1;
        player_a.max_streak = 4;
    }
    {
        let player_b = game.player_mut(id_of(&game, "B")?).context("B missing")?;
        player_b.wins = 2;
        player_b.losses = 0;
        player_b.max_streak = 1;
    }
    {
        let player_c = game.player_mut(id_of(&game, "C")?).context("C missing")?;
        player_c.wins = 1;
        player_c.losses = 0;
        player_c.max_streak = 3;
    }
    {
        let player_d = game.player_mut(id_of(&game, "D")?).context("D missing")?;
        player_d.wins = 1;
        player_d.losses = 2;
        player_d.max_streak = 1;
    }
    let ranked_names = names_of(&game, &game.finished_stats_ranked_ids());
    assert_eq!(ranked_names, vec!["B", "A", "C", "D"]);
    Ok(())
}

#[test]
fn elimination_order_ranking_puts_champion_first_then_latest_eliminated() -> Result<()> {
    let directory = temp_dir("elimination_rank")?;
    let mut game = build_game(
        &[("A", 3), ("B", 3), ("C", 3), ("D", 3)],
        &[(2, Some("A"), Some("B"), &["C"])],
        &["D"],
        &directory.join("states.json"),
    )?;
    let player_b = id_of(&game, "B")?;
    let player_c = id_of(&game, "C")?;
    let player_d = id_of(&game, "D")?;
    assert!(game.player_quit(player_b));
    assert!(game.player_quit(player_d));
    assert!(game.player_quit(player_c));
    assert_eq!(game.game_state, GameState::Finished);
    assert_eq!(game.winner, Some(id_of(&game, "A")?));
    let ranked_names = names_of(&game, &game.elimination_ranked_ids());
    assert_eq!(ranked_names, vec!["A", "C", "D", "B"]);
    Ok(())
}

#[test]
fn add_challenger_and_destiny_change() -> Result<()> {
    let directory = temp_dir("join_destiny")?;
    let mut game = build_game(
        &[("A", 3), ("B", 3)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &directory.join("states.json"),
    )?;

    let new_player_id = game
        .add_challenger("新选手", 4)
        .map_err(anyhow::Error::msg)?;
    assert_eq!(game.outside_waiting, vec![new_player_id]);
    assert_eq!(
        game.player(new_player_id)
            .context("new player missing")?
            .current_lives,
        4
    );
    assert_eq!(game.get_state_description(1), "挑战者加入: 新选手(HP:4)");
    assert!(game.add_challenger("A", 2).is_err());

    let player_b = id_of(&game, "B")?;
    assert!(game.destiny_change(player_b, 1).is_ok());
    assert_eq!(
        game.player(player_b)
            .context("player B missing")?
            .current_lives,
        1
    );
    assert!(game.destiny_change(player_b, 1).is_err());
    assert!(game.destiny_change(player_b, 4).is_err());
    assert!(game.destiny_change(player_b, 0).is_err());
    assert_eq!(game.get_state_description(2), "逆天改命: B HP 3→1");
    Ok(())
}

#[test]
fn state_history_restore_truncates_and_persists_python_compatible_json() -> Result<()> {
    let directory = temp_dir("history")?;
    let path = directory.join("game_states.json");
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &path,
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    assert_eq!(game.get_state_count(), 2);

    assert!(game.restore_state(0));
    assert_eq!(
        game.player(id_of(&game, "B")?)
            .context("player B missing")?
            .current_lives,
        2
    );
    assert_eq!(game.outside_waiting, vec![id_of(&game, "C")?]);
    assert_eq!(game.match_records.len(), 0);

    assert!(game.restore_state(1));
    assert_eq!(
        game.player(id_of(&game, "B")?)
            .context("player B missing")?
            .current_lives,
        1
    );

    assert!(game.restore_state(0));
    let player_a = id_of(&game, "A")?;
    assert!(game.eliminate_player(player_a, 2));
    assert_eq!(game.get_state_count(), 2);
    assert!(game.get_state_description(1).contains("A 判负离场"));

    let raw_json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
    assert!(
        raw_json
            .get("state_history")
            .context("missing state_history")?
            .is_array()
    );
    assert!(raw_json.get("current_state_index").is_some());
    assert!(raw_json.get("max_states").is_some());
    let snapshot = &raw_json["state_history"][0];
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
        assert!(snapshot.get(key).is_some(), "missing key {key}");
    }
    assert_eq!(snapshot["game_state"], "running");
    assert!(snapshot["players"].get("A").is_some());
    assert!(snapshot["tables"].get("2").is_some());

    let mut loaded = Game::with_state_file(&path);
    assert!(loaded.load_states_from_file());
    assert_eq!(loaded.game_state, GameState::Running);
    assert_eq!(loaded.get_state_count(), 2);
    assert_eq!(loaded.get_current_state_index(), 1);
    assert_eq!(loaded.players.len(), 3);
    assert!(
        loaded
            .player(id_of(&loaded, "A")?)
            .context("player A missing")?
            .current_lives
            == 1
    );

    let bad = directory.join("bad.json");
    fs::write(&bad, "{not json")?;
    let mut bad_game = Game::with_state_file(&bad);
    assert!(!bad_game.load_states_from_file());
    let mut missing = Game::with_state_file(directory.join("missing.json"));
    assert!(!missing.load_states_from_file());
    Ok(())
}

#[test]
fn finish_detection_sets_winner_when_one_player_remains() -> Result<()> {
    let directory = temp_dir("finish")?;
    let mut game = build_game(
        &[("A", 2), ("B", 1)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &directory.join("states.json"),
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    assert_eq!(game.game_state, GameState::Finished);
    assert_eq!(game.winner, Some(id_of(&game, "A")?));
    assert_eq!(game.get_remaining_players_count(), 1);

    let last_snapshot = game
        .state_history
        .last()
        .context("state history should not be empty")?;
    assert_eq!(last_snapshot.game_state, "finished");
    assert_eq!(last_snapshot.winner.as_deref(), Some("A"));
    let path = directory.join("states.json");
    let reloaded =
        super::snapshot::GameStatesFile::load(&path).context("saved state file should load")?;
    let saved_last_snapshot = reloaded
        .state_history
        .last()
        .context("saved state history should not be empty")?;
    assert_eq!(saved_last_snapshot.game_state, "finished");
    assert_eq!(saved_last_snapshot.winner.as_deref(), Some("A"));
    Ok(())
}

#[test]
fn finish_detection_after_quit_persists_finished_state() -> Result<()> {
    let directory = temp_dir("finish_quit")?;
    let path = directory.join("states.json");
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &path,
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.player_quit(player_b));
    assert_eq!(game.game_state, GameState::Finished);
    assert_eq!(game.winner, Some(id_of(&game, "A")?));
    let last_snapshot = game
        .state_history
        .last()
        .context("state history should not be empty")?;
    assert_eq!(last_snapshot.game_state, "finished");
    assert_eq!(last_snapshot.winner.as_deref(), Some("A"));
    let reloaded =
        super::snapshot::GameStatesFile::load(&path).context("saved state file should load")?;
    let saved_last_snapshot = reloaded
        .state_history
        .last()
        .context("saved state history should not be empty")?;
    assert_eq!(saved_last_snapshot.game_state, "finished");
    assert_eq!(saved_last_snapshot.winner.as_deref(), Some("A"));
    Ok(())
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
fn csv_exports_match_original_format() -> Result<()> {
    let directory = temp_dir("csv")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &directory.join("states.json"),
    )?;
    let now = NaiveDate::from_ymd_opt(2026, 12, 20)
        .context("invalid test date")?
        .and_hms_opt(17, 30, 25)
        .context("invalid test time")?;
    let filename =
        export::export_match_records(&game, &now, &directory).map_err(anyhow::Error::msg)?;
    assert_eq!(filename, "比赛对局详情_20261220_173025.csv");
    let bytes = fs::read(directory.join(&filename))?;
    assert_eq!(&bytes[0..3], b"\xEF\xBB\xBF");
    let text = String::from_utf8(bytes[3..].to_vec())?;
    assert!(text.starts_with("桌号,时间,胜者,负者"));
    assert!(text.contains("暂无对局记录"));

    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    let filename =
        export::export_match_records(&game, &now, &directory).map_err(anyhow::Error::msg)?;
    let text = String::from_utf8(fs::read(directory.join(&filename))?[3..].to_vec())?;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[1].starts_with("2,"));
    assert!(lines[1].contains(",A,B"));

    let stats_filename =
        export::export_streak_stats(&game, StatsSortField::MaxStreak, true, &now, &directory)
            .map_err(anyhow::Error::msg)?;
    assert_eq!(stats_filename, "核心数据统计_20261220_173025.csv");
    let text = String::from_utf8(fs::read(directory.join(&stats_filename))?[3..].to_vec())?;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "排名,姓名,最大连胜,当前连胜,胜场数,负场数,胜率");
    assert_eq!(lines[1], "1,A,1,1,1,0,100%");
    assert_eq!(lines[2], "2,B,0,0,0,1,0%");
    Ok(())
}

#[test]
fn custom_order_stats_export_preserves_given_ids() -> Result<()> {
    let directory = temp_dir("csv_custom_order")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &directory.join("states.json"),
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    let player_c = id_of(&game, "C")?;
    let now = NaiveDate::from_ymd_opt(2026, 12, 20)
        .context("invalid test date")?
        .and_hms_opt(17, 30, 25)
        .context("invalid test time")?;
    let filename =
        export::export_streak_stats_with_ids(&game, &[player_c, player_b], &now, &directory)
            .map_err(anyhow::Error::msg)?;
    let text = String::from_utf8(fs::read(directory.join(&filename))?[3..].to_vec())?;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "排名,姓名,最大连胜,当前连胜,胜场数,负场数,胜率");
    assert_eq!(lines[1], "1,C,0,0,0,0,0%");
    assert_eq!(lines[2], "2,B,0,0,0,1,0%");
    Ok(())
}

#[test]
fn fixed_participants_crud_and_persistence() -> Result<()> {
    let directory = temp_dir("fixed")?;
    let path = directory.join("fixed_participants.json");
    let mut manager = FixedParticipantManager::new(&path);
    assert!(
        manager
            .add_participant(FixedParticipant::new("张三", "123", "a@b.c", "地址", 3))
            .is_ok()
    );
    assert!(
        manager
            .add_participant(FixedParticipant::new("张三", "456", "", "", 2))
            .is_err()
    );
    assert_eq!(manager.get_all_names(), vec!["张三".to_string()]);
    assert_eq!(
        manager
            .get_participant("张三")
            .context("participant missing")?
            .initial_hp,
        3
    );

    assert!(
        manager
            .update_participant(
                "张三",
                FixedParticipant::new("李四", "456", "x@y.z", "新地址", 5)
            )
            .is_ok()
    );
    assert!(manager.get_participant("张三").is_none());
    assert_eq!(
        manager
            .get_participant("李四")
            .context("participant missing")?
            .initial_hp,
        5
    );
    assert!(
        manager
            .update_participant("不存在", FixedParticipant::new("王五", "1", "", "", 2))
            .is_err()
    );

    let raw_json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
    assert_eq!(raw_json["李四"]["contact"], "456");

    let reloaded = FixedParticipantManager::new(&path);
    assert_eq!(reloaded.get_all_names(), vec!["李四".to_string()]);
    let mut manager = reloaded;
    assert!(manager.delete_participant("李四").is_ok());
    assert!(manager.delete_participant("李四").is_err());
    assert!(manager.is_empty());
    Ok(())
}

#[test]
fn fixed_participants_save_failure_keeps_memory_unchanged() -> Result<()> {
    let directory = temp_dir("fixed_rollback")?;
    let path = directory.join("fixed_participants.json");
    let mut manager = FixedParticipantManager::new(&path);
    assert!(
        manager
            .add_participant(FixedParticipant::new("张三", "123", "", "", 2))
            .is_ok()
    );

    // 用同名目录替换文件，使后续写入失败
    fs::remove_file(&path)?;
    fs::create_dir(&path)?;

    assert!(manager.delete_participant("张三").is_err());
    assert_eq!(manager.get_all_names(), vec!["张三".to_string()]);
    assert!(
        manager
            .update_participant("张三", FixedParticipant::new("李四", "456", "", "", 4))
            .is_err()
    );
    assert!(manager.get_participant("张三").is_some());
    assert!(manager.get_participant("李四").is_none());

    let mut fresh = FixedParticipantManager::new(&path);
    assert!(
        fresh
            .add_participant(FixedParticipant::new("张三", "123", "", "", 2))
            .is_err()
    );
    assert!(fresh.is_empty());
    Ok(())
}

#[test]
fn fixed_participants_corrupt_file_loads_empty() -> Result<()> {
    let directory = temp_dir("fixed_corrupt")?;
    let path = directory.join("fixed_participants.json");
    fs::write(&path, "{ not valid json")?;
    let manager = FixedParticipantManager::new(&path);
    assert!(manager.is_empty());
    Ok(())
}

#[test]
fn python_style_state_fixture_loads() -> Result<()> {
    let directory = temp_dir("python_fixture")?;
    let path = directory.join("game_states.json");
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
    fs::write(&path, fixture)?;

    let mut game = Game::with_state_file(&path);
    assert!(game.load_states_from_file());
    assert_eq!(game.game_name, "旧数据");
    assert_eq!(game.players.len(), 3);
    assert_eq!(game.outside_waiting.len(), 1);
    assert_eq!(names_of(&game, &game.outside_waiting), vec!["乙"]);
    assert_eq!(game.eliminated.len(), 1);
    assert!(game.tables_to_close.contains(&2));
    let table = game.get_table_by_id(2).context("table 2 missing")?;
    let host_id = table.host.context("host should exist")?;
    assert_eq!(names_of(&game, &[host_id]), vec!["甲"]);
    assert_eq!(game.match_records.len(), 1);
    let start_time: NaiveDateTime = game.match_records[0].start_time;
    assert_eq!(start_time.format("%H:%M:%S").to_string(), "10:00:00");
    Ok(())
}

#[test]
fn start_game_on_reused_game_resets_previous_progress() -> Result<()> {
    let directory = temp_dir("restart_reuse")?;
    let path = directory.join("states.json");
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &path,
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    assert!(game.eliminate_player(player_b, 2));
    assert_eq!(game.game_state, GameState::Finished);
    assert!(!game.match_records.is_empty());
    assert_eq!(game.get_state_count(), 3);

    assert!(game.start_game(Some(vec![2]), "重开"));
    assert_eq!(game.game_state, GameState::Running);
    assert_eq!(game.game_name, "重开");
    assert_eq!(game.get_state_count(), 1);
    assert_eq!(game.get_current_state_index(), 0);
    assert!(game.match_records.is_empty());
    assert!(game.eliminated.is_empty());
    assert!(game.pending_table_closures.is_empty());
    assert_eq!(game.winner, None);
    for player in &game.players {
        assert_eq!(player.current_lives, player.initial_lives);
        assert_eq!(player.wins, 0);
        assert_eq!(player.losses, 0);
        assert_eq!(player.streak, 0);
        assert_eq!(player.max_streak, 0);
    }
    Ok(())
}

#[test]
fn eliminate_player_rejects_non_participant_without_side_effects() -> Result<()> {
    let directory = temp_dir("elim_non_participant")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &directory.join("states.json"),
    )?;
    let player_c = id_of(&game, "C")?;
    assert!(!game.eliminate_player(player_c, 2));
    assert_eq!(
        game.player(player_c)
            .context("player C missing")?
            .current_lives,
        2
    );
    assert_eq!(game.player(player_c).context("player C missing")?.losses, 0);
    assert!(game.match_records.is_empty());
    assert_eq!(game.get_state_count(), 1);
    Ok(())
}

#[test]
fn player_quit_rejects_unplaced_player_without_mutation() -> Result<()> {
    let directory = temp_dir("quit_unplaced")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &[],
        &directory.join("states.json"),
    )?;
    let unplaced_id = game.next_player_id;
    game.next_player_id += 1;
    game.players.push(Player::new(unplaced_id, "X", 3));

    assert!(!game.player_quit(unplaced_id));
    let unplaced = game
        .player(unplaced_id)
        .context("unplaced player missing")?;
    assert_eq!(unplaced.current_lives, 3);
    assert_eq!(unplaced.losses, 0);
    assert!(!game.eliminated.contains(&unplaced_id));
    Ok(())
}

#[test]
fn manual_close_empty_table_cleans_close_markers() -> Result<()> {
    let directory = temp_dir("close_empty")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2)],
        &[(2, Some("A"), Some("B"), &[]), (3, None, None, &[])],
        &[],
        &directory.join("states.json"),
    )?;
    assert!(game.manual_close_table(3));
    let table = game.get_table_by_id(3).context("table 3 missing")?;
    assert!(!table.active);
    assert!(!game.tables_to_close.contains(&3));
    assert!(!game.closing_tables.contains(&3));
    assert_eq!(game.get_active_tables_count(), 1);
    Ok(())
}

#[test]
fn failed_state_load_keeps_existing_history() -> Result<()> {
    let directory = temp_dir("load_rollback")?;
    let path = directory.join("states.json");
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &path,
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    assert_eq!(game.get_state_count(), 2);

    fs::write(
        &path,
        r#"{"state_history": [], "current_state_index": -1, "max_states": 10000}"#,
    )?;
    assert!(!game.load_states_from_file());
    assert_eq!(game.get_state_count(), 2);
    assert_eq!(game.get_current_state_index(), 1);
    assert_eq!(game.players.len(), 3);

    let mut raw_json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
    raw_json["state_history"] = serde_json::json!([
        {
            "description": "初始状态",
            "players": {
                "A": {"name": "A", "initial_lives": 2, "current_lives": 2, "position": "2号台擂主", "table_id": 2},
                "B": {"name": "B", "initial_lives": 2, "current_lives": 2, "position": "2号台挑战者", "table_id": 2}
            },
            "tables": {
                "2": {"table_id": 2, "host": "A", "challenger": "B", "waiting": [], "active": true}
            },
            "outside_waiting": [],
            "eliminated": [],
            "game_state": "running",
            "winner": null,
            "tables_to_close": {},
            "closing_tables": {},
            "leftover_tables_queue": [],
            "match_records": [],
            "initial_table_count": 1,
            "game_name": "回退索引",
            "table_priority": [2],
            "table_close_order": [2]
        }
    ]);
    raw_json["current_state_index"] = serde_json::json!(99);
    fs::write(&path, serde_json::to_string_pretty(&raw_json)?)?;
    let mut loaded = Game::with_state_file(&path);
    assert!(loaded.load_states_from_file());
    assert_eq!(loaded.get_state_count(), 1);
    assert_eq!(loaded.get_current_state_index(), 0);
    assert_eq!(loaded.game_name, "回退索引");
    Ok(())
}

#[test]
fn unpaired_match_record_is_still_exported() -> Result<()> {
    let directory = temp_dir("csv_unpaired")?;
    let mut game = build_game(
        &[("A", 2), ("B", 2), ("C", 2)],
        &[(2, Some("A"), Some("B"), &[])],
        &["C"],
        &directory.join("states.json"),
    )?;
    let player_b = id_of(&game, "B")?;
    assert!(game.eliminate_player(player_b, 2));
    game.match_records.truncate(1);
    let now = NaiveDate::from_ymd_opt(2026, 12, 20)
        .context("invalid test date")?
        .and_hms_opt(17, 30, 25)
        .context("invalid test time")?;
    let filename =
        export::export_match_records(&game, &now, &directory).map_err(anyhow::Error::msg)?;
    let bytes = fs::read(directory.join(&filename))?;
    let text = String::from_utf8(bytes[3..].to_vec())?;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[1].starts_with("2,"));
    assert!(lines[1].ends_with(",A,"));
    Ok(())
}
