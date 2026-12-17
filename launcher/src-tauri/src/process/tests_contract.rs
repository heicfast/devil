//! The launch contract, pinned: the argv and `LARP_*` environment every
//! action builds. A regression here is a silent settings no-op in the UI
//! (the rain-fix toggle sat unwired — stored, shown, never set — because
//! nothing asserted the environment it should produce).
//!
//! Revival of the tests_contract module: the old file asserted FSR/XeSS
//! runtime dirs and an `isolated()` harness that no longer exist; this one
//! pins today's surface only — the managed-key clearing, the per-kind base
//! environment, and every launch option the UI stores actually reaching
//! the child as a `LARP_*` value (or a CLI flag).

use super::*;
use serde_json::{json, to_value};
use std::collections::BTreeMap;

fn fixture(root: &Path) -> Config {
    let game = root.join("game $ 雪");
    fs::create_dir_all(&game).unwrap();
    fs::create_dir_all(root.join("shader-replace")).unwrap();
    fs::write(game.join(config::GAME_EXE), "").unwrap();
    fs::write(root.join("vodka.exe"), "").unwrap();
    Config {
        paths: config::Paths {
            larp_exe: root.join("vodka.exe"),
            game_dir: game,
            cache_dir: root.join("warm cache"),
            data_dir: root.join("profile"),
            ..Default::default()
        },
        ..Default::default()
    }
}

// Expand only the expected paths. Keep the actual argv and env byte-for-byte,
// including Windows separators, spaces and the spelling of the supplied root.
fn expand(root: &Path, value: &str) -> String {
    match value.strip_prefix("@/") {
        Some(path) => root
            .join(path.replace('/', std::path::MAIN_SEPARATOR_STR))
            .into_os_string()
            .into_string()
            .unwrap(),
        None => value.to_owned(),
    }
}

type Env = BTreeMap<String, String>;

fn env_of(child: &Command, root: &Path) -> Env {
    child
        .get_envs()
        .filter_map(|(key, value)| {
            Some((
                key.to_str().unwrap().to_owned(),
                expand(root, value?.to_str().unwrap()),
            ))
        })
        .collect()
}

fn action(config: &Config, root: &Path, kind: Kind) -> Command {
    config.validate().unwrap();
    prepare_command(config, root, kind).unwrap()
}

#[test]
fn default_play_command_carries_the_directory_contract() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let config = fixture(root);
    let child = action(&config, root, Kind::Play);
    assert_eq!(child.get_program(), root.join("vodka.exe").as_os_str());
    assert_eq!(child.get_current_dir(), Some(root));
    let env = env_of(&child, root);
    for key in ["LARP_LOG", "NO_COLOR"] {
        assert!(env.contains_key(key), "{key} missing");
    }
    for (key, rel) in [
        ("LARP_CACHE_DIR", "warm cache"),
        ("LARP_DATA_DIR", "profile"),
        ("LARP_GAME_DIR", "game $ 雪"),
        ("LARP_SHADER_REPLACE", "shader-replace"),
    ] {
        assert_eq!(
            env.get(key).map(String::as_str),
            Some(expand(root, &format!("@/{rel}")).as_str()),
            "{key} must point at the configured path"
        );
    }
    assert!(
        child
            .get_args()
            .map(|v| v.to_str().unwrap())
            .any(|a| a == "run"),
        "play runs the title through `run`"
    );
}

#[test]
fn weather_and_rain_fixes_reach_the_child() {
    // The rain-fix toggle's value must arrive as LARP_RAIN_FIX: it sat
    // unwired (stored, never set) until this contract was pinned.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut config = fixture(root);
    config.launch.weather_fix = true;
    config.launch.rain_fix = true;
    let child = action(&config, root, Kind::Play);
    let env = env_of(&child, root);
    assert_eq!(env.get("LARP_WEATHER_FIX").map(String::as_str), Some("1"));
    assert_eq!(env.get("LARP_RAIN_FIX").map(String::as_str), Some("1"));
}

#[test]
fn vsync_async_compute_and_ds_flags_map_to_their_values() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut config = fixture(root);
    config.launch.vsync = true;
    config.launch.async_compute = false;
    config.launch.ds_triggers = false;
    config.launch.skip_intro = true;
    let child = action(&config, root, Kind::Play);
    let env = env_of(&child, root);
    assert_eq!(env.get("LARP_VSYNC").map(String::as_str), Some("1"));
    assert_eq!(env.get("LARP_ASYNC_COMPUTE").map(String::as_str), Some("0"));
    assert_eq!(env.get("LARP_DS_TRIGGERS").map(String::as_str), Some("0"));
    assert!(
        child
            .get_args()
            .map(|v| v.to_str().unwrap())
            .any(|a| a == "-skipToIIS"),
        "skip_intro must pass the title its -skipToIIS flag"
    );
}

#[test]
fn managed_keys_from_the_launcher_environment_do_not_leak() {
    // A LARP_* key the launcher owns is cleared even when the launcher
    // process itself carries it; anything else passes through untouched.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let config = fixture(root);
    // SAFETY of the test only: single-threaded test, removed at the end.
    unsafe { std::env::set_var("LARP_RAIN_FIX", "0") };
    unsafe { std::env::set_var("LARP_RT_FAST_TRACE", "1") };
    let child = action(&config, root, Kind::Play);
    let env = env_of(&child, root);
    unsafe { std::env::remove_var("LARP_RAIN_FIX") };
    unsafe { std::env::remove_var("LARP_RT_FAST_TRACE") };
    assert!(
        !env.contains_key("LARP_RAIN_FIX"),
        "a managed key must not leak the launcher's own value: the toggle owns it"
    );
    assert_eq!(
        env.get("LARP_RT_FAST_TRACE").map(String::as_str),
        Some("1"),
        "a user's diagnostic override passes through"
    );
}

#[test]
fn line_sources_serialize_as_the_frontend_expects() {
    let lines = [
        Line {
            source: "launcher",
            text: "Starting".into(),
        },
        Line {
            source: "stdout",
            text: "1/2".into(),
        },
        Line {
            source: "stderr",
            text: "warning".into(),
        },
    ];
    assert_eq!(
        to_value(&lines[..]).unwrap(),
        json!([
            {"source": "launcher", "text": "Starting"},
            {"source": "stdout", "text": "1/2"},
            {"source": "stderr", "text": "warning"}
        ])
    );
}
