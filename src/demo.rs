//! Demo mode (`--demo`): an invented laptop for showing the app. Nothing here reads or changes the real computer, and
//! the settings, history and session live in a throwaway folder that starts over on every run.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use crate::backend::Backend;
use crate::cleanup::{self, Analysis, CleanupResult, Tally};
use crate::debloat::{self, ItemState};
use crate::drivers::{self, Gpu, GpuUpdate, InstallReport, Installed, InstallerError, Update, Vendor};
use crate::eco_mode::DIMMED_BRIGHTNESS;
use crate::game_mode::{Activation, Item};
use crate::games::{self, Game, Launch};
use crate::i18n::Texts;
use crate::storage::{
    self, ClosedProgram, Config, EcoRestore, Force, HistoryDate, HistoryEntry, HistoryKind, Launcher, ProgramConfig, ScreenRate, Session, Stamp,
    Summary,
};
use crate::system::{self, PowerMode};
use crate::watcher;

pub const ARG: &str = "--demo";

const DIR: &str = "Clutch-demo";
const WSL: &str = "WSL";
const MB: u64 = 1024 * 1024;
const GB: u64 = 1024 * MB;

/// Programs with an open window, as (process, name).
const OPEN: [(&str, &str); 6] = [
    ("Code", "Visual Studio Code"),
    ("chrome", "Google Chrome"),
    ("WhatsApp", "WhatsApp"),
    ("Spotify", "Spotify"),
    ("obs64", "OBS Studio"),
    ("Notion", "Notion"),
];
/// Processes that do not close when asked, like an editor with unsaved work.
const HOLDS_OPEN: [&str; 1] = ["Code"];

const SCREEN: (u32, u32) = (2560, 1600);
const SCREEN_HZ: u32 = 120;
const SCREEN_MAX_HZ: u32 = 165;
const SCREEN_LOWEST_HZ: u32 = 60;
const SCREEN_DEVICE: &str = r"\\.\DISPLAY1";
const BRIGHTNESS: u8 = 70;
const SAVER_THRESHOLD: u32 = 20;
const MEMORY_BEFORE: u64 = 4 * GB + 120 * MB;
const MEMORY_AFTER: u64 = 9 * GB + 610 * MB;
const FREE_SPACE: u64 = 61 * GB + 310 * MB;

const GAMES: [(&str, &str, Launcher); 3] = [
    ("starfall-drift", "Starfall Drift", Launcher::Steam),
    ("ironvale-tactics", "Ironvale Tactics", Launcher::Epic),
    ("neon-harbor", "Neon Harbor", Launcher::Gog),
];

/// What a cleanup category holds here: bytes the user can clean, bytes that need administrator rights, and whether
/// the size can only be known by cleaning.
struct Spot {
    id: &'static str,
    user: u64,
    admin: u64,
    unknown: bool,
}

const SPOTS: [Spot; 17] = [
    Spot { id: "temp", user: 1840 * MB, admin: 0, unknown: false },
    Spot { id: "windows-temp", user: 0, admin: 640 * MB, unknown: false },
    Spot { id: "windows-update", user: 0, admin: 2 * GB + 110 * MB, unknown: false },
    Spot { id: "delivery-optimization", user: 0, admin: 410 * MB, unknown: false },
    Spot { id: "crash-dumps", user: 0, admin: 96 * MB, unknown: false },
    Spot { id: "component-store", user: 0, admin: 780 * MB, unknown: true },
    Spot { id: "vscode", user: 730 * MB, admin: 0, unknown: false },
    Spot { id: "chrome", user: GB + 220 * MB, admin: 0, unknown: false },
    Spot { id: "edge", user: 268 * MB, admin: 0, unknown: false },
    Spot { id: "discord", user: 455 * MB, admin: 0, unknown: false },
    Spot { id: "steam", user: 380 * MB, admin: 0, unknown: false },
    Spot { id: "dev-caches", user: 3 * GB + 410 * MB, admin: 0, unknown: false },
    Spot { id: "amd-installers", user: 0, admin: GB + 100 * MB, unknown: false },
    Spot { id: "program-leftovers", user: 0, admin: 220 * MB, unknown: false },
    Spot { id: "recycle-bin", user: 512 * MB, admin: 0, unknown: false },
    Spot { id: "directx-shaders", user: 640 * MB, admin: 0, unknown: false },
    Spot { id: "old-drivers", user: 0, admin: GB + 300 * MB, unknown: false },
];
const STALE_EXTENSIONS: usize = 4;
const FILES_IN_USE: u64 = 12;

const DEBLOAT_APPLIED: [&str; 3] = ["advertising-id", "explorer-notices", "feedback-requests"];
const DEBLOAT_PARTIAL: [&str; 1] = ["telemetry-services"];
const DEBLOAT_ABSENT: [&str; 6] = ["app-cortana", "app-mixed-reality", "app-3d", "app-people", "app-maps", "app-movies-tv"];

const GPU_NAME: &str = "AMD Radeon Graphics";
const GPU_DRIVER: &str = "32.0.21025.1003";
const GPU_DRIVER_DATE: &str = "2026-10-21";
const GPU_SOFTWARE: &str = "26.10.2";
/// Driver updates offered, as (id, title, provider, class, date, size). The vendors are fictitious.
const UPDATES: [(&str, &str, &str, &str, &str, u64); 3] = [
    ("5f0c2a1e-7d3b-4c9a-9e21-3b6f8d4a0c11", "Contoso - Audio - 6.0.9800.1", "Contoso", "MEDIA", "2026-10-02", 18 * MB),
    ("a41d9c07-2be8-4f15-8d3a-6c90e1f27b54", "Fabrikam - Bluetooth - 23.110.0.4", "Fabrikam", "Bluetooth", "2026-09-18", 12 * MB),
    ("c7e3b2d9-0f64-4a8e-b1c5-92d7a3e6f018", "Contoso - Firmware - 1.24.0", "Contoso", "Firmware", "2026-08-30", 9 * MB),
];
const UPDATE_SUCCEEDED: i32 = 2;

const STEP: Duration = Duration::from_millis(700);
const SHORT_STEP: Duration = Duration::from_millis(60);
const CLEAN_STEP: Duration = Duration::from_millis(200);
const LONG_STEP: Duration = Duration::from_millis(1500);

/// What the demo laptop remembers between actions.
struct State {
    closed: HashMap<String, Vec<&'static str>>,
    wsl_on: bool,
    cleaned: HashSet<&'static str>,
    free_space: u64,
    debloat: HashMap<String, ItemState>,
    installed_updates: HashSet<&'static str>,
}

impl State {
    fn is_closed(&self, process: &str) -> bool {
        self.closed.values().any(|processes| processes.contains(&process))
    }

    fn open_processes(&self, program: &ProgramConfig) -> Vec<&'static str> {
        OPEN.iter()
            .map(|(process, _)| *process)
            .filter(|process| program.processes.iter().any(|n| n.eq_ignore_ascii_case(process)) && !self.is_closed(process))
            .collect()
    }
}

pub struct Demo {
    state: Mutex<State>,
}

/// Points the app's data to an empty throwaway folder with an invented history. Must run before anything is read.
pub fn prepare_storage() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(DIR);
    if !storage::use_data_dir(dir.clone()) {
        return Err(Error::other("the data folder was already chosen"));
    }
    match fs::remove_dir_all(&dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    fs::create_dir_all(&dir)?;
    storage::save_history(&history())
}

fn history() -> Vec<HistoryEntry> {
    let entry = |(year, month, day, hour, minute), kind, freed, summary| HistoryEntry {
        date: HistoryDate::Local(Stamp { year, month, day, hour, minute }),
        kind,
        freed,
        summary,
    };
    vec![
        entry((2026, 12, 6, 21, 14), HistoryKind::GameMode, 0, Summary::GameMode { game: Some(GAMES[0].1.into()), seconds: 7_420 }),
        entry((2026, 12, 4, 9, 2), HistoryKind::Cleanup, 4 * GB + 380 * MB, Summary::Cleanup { categories: 7 }),
        entry((2026, 11, 29, 14, 40), HistoryKind::EcoMode, 0, Summary::EcoMode { eco_seconds: 10_260 }),
        entry((2026, 11, 27, 22, 5), HistoryKind::GameMode, 0, Summary::GameMode { game: Some(GAMES[1].1.into()), seconds: 5_310 }),
    ]
}

fn pause(duration: Duration) {
    thread::sleep(duration);
}

fn percent(value: u8) -> String {
    format!("{value}%")
}

fn screen(t: &Texts, hz: u32) -> String {
    t.screen_mode(SCREEN.0, SCREEN.1, hz, false)
}

fn spot(id: &str) -> Option<&'static Spot> {
    SPOTS.iter().find(|s| s.id == id)
}

impl Demo {
    pub fn new() -> Self {
        let debloat = debloat::catalog()
            .items
            .into_iter()
            .map(|item| {
                let state = match item.id.as_str() {
                    id if DEBLOAT_APPLIED.contains(&id) => ItemState::Applied,
                    id if DEBLOAT_PARTIAL.contains(&id) => ItemState::Partial,
                    id if DEBLOAT_ABSENT.contains(&id) => ItemState::Absent,
                    _ => ItemState::NotApplied,
                };
                (item.id, state)
            })
            .collect();
        let state = State {
            closed: HashMap::new(),
            wsl_on: true,
            cleaned: HashSet::new(),
            free_space: FREE_SPACE,
            debloat,
            installed_updates: HashSet::new(),
        };
        Demo { state: Mutex::new(state) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("the demo state is poisoned")
    }

    /// Asks the programs to close; the ones that hold open stay unless their policy allows terminating them.
    fn close(&self, programs: &[ProgramConfig], t: &Texts) -> Vec<(Item, Option<ClosedProgram>)> {
        let mut state = self.state();
        programs
            .iter()
            .filter_map(|program| {
                let open = state.open_processes(program);
                let holds = open.iter().any(|process| HOLDS_OPEN.contains(process));
                match (open.is_empty(), holds, program.force) {
                    (true, _, _) => None,
                    (false, true, Force::Never | Force::WhenWindowless) => Some((Item::warning(&program.name, t.still_open, t.maybe_unsaved), None)),
                    (false, _, _) => {
                        state.closed.insert(program.name.clone(), open);
                        let record = ClosedProgram { name: program.name.clone(), path: None, aumid: None };
                        Some((Item::ok(&program.name, t.closed), Some(record)))
                    }
                }
            })
            .collect()
    }

    fn open_programs_item(&self, programs: &[ProgramConfig], t: &Texts) -> Item {
        let state = self.state();
        let open: Vec<&str> = programs.iter().filter(|p| !state.open_processes(p).is_empty()).map(|p| p.name.as_str()).collect();
        match open.is_empty() {
            true => Item::ok(t.heavy_programs, t.none_open),
            false => Item::neutral(t.heavy_programs, open.join(", ")),
        }
    }

    fn wsl_item(&self, t: &Texts) -> Item {
        match self.state().wsl_on {
            true => Item::neutral(WSL, t.wsl_running),
            false => Item::ok(WSL, t.wsl_off),
        }
    }

    fn shutdown_wsl(&self, t: &Texts) -> Item {
        self.state().wsl_on = false;
        Item::ok(WSL, t.wsl_off)
    }

    fn eco_programs(config: &Config) -> Vec<ProgramConfig> {
        config.programs.iter().filter(|p| config.eco.close.contains(&p.name)).cloned().collect()
    }
}

impl Default for Demo {
    fn default() -> Self {
        Self::new()
    }
}

impl Backend for Demo {
    fn free_space(&self) -> Option<u64> {
        Some(self.state().free_space)
    }

    fn overview(&self, config: &Config, t: &Texts) -> (Vec<Item>, Vec<Game>) {
        let enabled: Vec<ProgramConfig> = config.programs.iter().filter(|p| p.enabled).cloned().collect();
        let balanced = t.power_mode_name(PowerMode::Balanced);
        let items = vec![
            self.open_programs_item(&enabled, t),
            self.wsl_item(t),
            Item::warning(t.charger, t.unplugged, t.plug_in),
            match config.best_performance {
                true => Item::neutral(t.power_mode, balanced),
                false => Item::warning(t.power_mode, balanced, t.could_not_set_best),
            },
            Item::neutral(t.available_memory, t.size(MEMORY_BEFORE)),
            Item::warning(t.laptop_screen, screen(t, SCREEN_HZ), t.supports_hz(SCREEN_MAX_HZ)),
        ];
        let mut games: Vec<Game> = GAMES
            .iter()
            .map(|(id, name, launcher)| Game {
                launcher: *launcher,
                id: id.to_string(),
                name: name.to_string(),
                install_dir: PathBuf::new(),
                launch: Launch::Uri(String::new()),
            })
            .chain(config.custom_games.iter().filter_map(games::custom_game))
            .collect();
        games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        (items, games)
    }

    fn eco_overview(&self, config: &Config, t: &Texts) -> Vec<Item> {
        let balanced = t.power_mode_name(PowerMode::Balanced);
        vec![
            Item::ok(t.charger, t.unplugged),
            match config.eco.power_efficiency {
                true => Item::neutral(t.power_mode, balanced),
                false => Item::warning(t.power_mode, balanced, t.could_not_set_efficiency),
            },
            Item::neutral(t.energy_saver, t.wsl_off),
            Item::neutral(t.laptop_screen, screen(t, SCREEN_HZ)).with_hint(t.can_lower_to(SCREEN_LOWEST_HZ)),
            Item::neutral(t.brightness, percent(BRIGHTNESS)),
            self.wsl_item(t),
            self.open_programs_item(&Self::eco_programs(config), t),
        ]
    }

    fn programs_to_add(&self, config: &Config) -> Vec<(String, String)> {
        let state = self.state();
        OPEN.iter()
            .filter(|(process, _)| !state.is_closed(process))
            .filter(|(process, _)| !config.programs.iter().any(|p| p.processes.iter().any(|n| n.eq_ignore_ascii_case(process))))
            .map(|(process, name)| (process.to_string(), name.to_string()))
            .collect()
    }

    fn activate(&self, config: &Config, game: Option<&Game>, t: &Texts, progress: &dyn Fn(&str)) -> Activation {
        progress(t.step_closing);
        pause(STEP);
        let enabled: Vec<ProgramConfig> = config.programs.iter().filter(|p| p.enabled).cloned().collect();
        let (mut items, closed): (Vec<Item>, Vec<Option<ClosedProgram>>) = self.close(&enabled, t).into_iter().unzip();
        if config.shutdown_wsl {
            progress(t.step_wsl);
            pause(STEP);
            items.push(self.shutdown_wsl(t));
        }
        progress(t.step_power);
        pause(STEP);
        items.push(Item::warning(t.charger, t.unplugged, t.plug_in));
        items.push(match config.best_performance {
            true => Item::ok(t.power_mode, t.power_mode_name(PowerMode::BestPerformance)),
            false => Item::neutral(t.power_mode, t.power_mode_name(PowerMode::Balanced)),
        });
        items.push(Item::ok(t.available_memory, t.size(MEMORY_AFTER)));
        items.push(Item::warning(t.laptop_screen, screen(t, SCREEN_HZ), t.supports_hz(SCREEN_MAX_HZ)));
        if let Some(g) = game {
            progress(t.step_game);
            pause(STEP);
            items.push(Item::ok(t.game, &g.name));
        }
        let session = Session {
            started_at: storage::now_epoch(),
            previous_power_mode: config.best_performance.then(|| system::guid_to_string(&system::BALANCED)),
            closed_programs: closed.into_iter().flatten().collect(),
            game: game.map(Game::chosen),
            game_folder: None,
            eco: None,
        };
        let _ = storage::save_session(&session);
        Activation { items, session }
    }

    fn activate_eco(&self, config: &Config, t: &Texts, progress: &dyn Fn(&str)) -> Activation {
        let eco = &config.eco;
        progress(t.step_closing);
        pause(STEP);
        let (mut items, closed): (Vec<Item>, Vec<Option<ClosedProgram>>) = self.close(&Self::eco_programs(config), t).into_iter().unzip();
        if eco.shutdown_wsl {
            progress(t.step_wsl);
            pause(STEP);
            items.push(self.shutdown_wsl(t));
        }
        progress(t.step_power);
        pause(STEP);
        items.push(Item::ok(t.charger, t.unplugged));
        items.push(match eco.power_efficiency {
            true => Item::ok(t.power_mode, t.power_mode_name(PowerMode::BestEfficiency)),
            false => Item::neutral(t.power_mode, t.power_mode_name(PowerMode::Balanced)),
        });
        if eco.energy_saver {
            items.push(Item::ok(t.energy_saver, t.saver_on));
        }
        progress(t.step_screen);
        pause(STEP);
        if eco.lower_refresh_rate {
            items.push(Item::ok(t.laptop_screen, screen(t, SCREEN_LOWEST_HZ)));
        }
        if eco.dim_screen {
            items.push(Item::ok(t.brightness, percent(DIMMED_BRIGHTNESS)));
        }
        let session = Session {
            started_at: storage::now_epoch(),
            previous_power_mode: eco.power_efficiency.then(|| system::guid_to_string(&system::BALANCED)),
            closed_programs: closed.into_iter().flatten().collect(),
            game: None,
            game_folder: None,
            eco: Some(EcoRestore {
                refresh_rates: match eco.lower_refresh_rate {
                    true => vec![ScreenRate { device: SCREEN_DEVICE.into(), hz: SCREEN_HZ }],
                    false => Vec::new(),
                },
                brightness: eco.dim_screen.then_some(BRIGHTNESS),
                saver_threshold: eco.energy_saver.then_some(SAVER_THRESHOLD),
                end_when_plugged_in: false,
            }),
        };
        let _ = storage::save_session(&session);
        Activation { items, session }
    }

    fn deactivate(&self, session: &Session, reopen: bool, t: &Texts) -> Vec<Item> {
        pause(STEP);
        let mut items = Vec::new();
        if session.previous_power_mode.is_some() {
            items.push(Item::ok(t.power_mode, t.power_back_to(t.power_mode_name(PowerMode::Balanced))));
        }
        if let Some(eco) = &session.eco {
            if eco.saver_threshold.is_some() {
                items.push(Item::ok(t.energy_saver, t.restored));
            }
            items.extend(eco.refresh_rates.iter().map(|rate| Item::ok(t.laptop_screen, screen(t, rate.hz))));
            items.extend(eco.brightness.map(|level| Item::ok(t.brightness, percent(level))));
        }
        if reopen {
            let mut state = self.state();
            for program in &session.closed_programs {
                state.closed.remove(&program.name);
                items.push(Item::ok(&program.name, t.reopened));
            }
        }
        let seconds = storage::now_epoch().saturating_sub(session.started_at);
        let (kind, summary) = match session.eco {
            Some(_) => (HistoryKind::EcoMode, Summary::EcoMode { eco_seconds: seconds }),
            None => (HistoryKind::GameMode, Summary::GameMode { game: session.game.as_ref().map(|g| g.name.clone()), seconds }),
        };
        storage::add_history(kind, 0, summary);
        storage::delete_session();
        items
    }

    fn close_programs(&self, programs: &[ProgramConfig], t: &Texts) -> Vec<Item> {
        pause(STEP);
        self.close(programs, t).into_iter().map(|(item, _)| item).collect()
    }

    fn analyze_cleanup(&self, t: &Texts, progress: &dyn Fn(&str)) -> Vec<Analysis> {
        cleanup::builtin_catalog()
            .categories
            .iter()
            .map(|category| {
                progress(category.name.get(t.language));
                pause(SHORT_STEP);
                let state = self.state();
                let blockers = category.blocked_by.iter().filter(|b| OPEN.iter().any(|(p, _)| p.eq_ignore_ascii_case(&b.process) && !state.is_closed(p)));
                match spot(&category.id).filter(|s| !state.cleaned.contains(s.id)) {
                    None => Analysis { id: category.id.clone(), ..Default::default() },
                    Some(spot) => Analysis {
                        id: category.id.clone(),
                        user_bytes: spot.user,
                        admin_bytes: None,
                        has_admin: spot.admin > 0,
                        unknown_size: spot.unknown,
                        details: match spot.id {
                            "vscode" => vec![t.stale_extensions(STALE_EXTENSIONS)],
                            _ => Vec::new(),
                        },
                        blockers: blockers.map(|b| b.name.clone()).collect(),
                    },
                }
            })
            .collect()
    }

    fn measure_system(&self, _t: &Texts) -> Result<HashMap<String, u64>, String> {
        pause(LONG_STEP);
        let state = self.state();
        Ok(SPOTS.iter().filter(|s| s.admin > 0 && !s.unknown && !state.cleaned.contains(s.id)).map(|s| (s.id.to_string(), s.admin)).collect())
    }

    fn clean(&self, ids: &[String], admin_ids: &[String], _recycle_folders: bool, t: &Texts, progress: &dyn Fn(&str)) -> (Vec<CleanupResult>, Option<String>) {
        let catalog = cleanup::builtin_catalog();
        for id in ids {
            if let Some(category) = catalog.categories.iter().find(|c| &c.id == id) {
                progress(category.name.get(t.language));
                pause(CLEAN_STEP);
            }
        }
        if !admin_ids.is_empty() {
            progress(t.system_items_waiting);
            pause(LONG_STEP);
        }
        let mut state = self.state();
        let results: Vec<CleanupResult> = ids
            .iter()
            .map(|id| {
                let bytes = spot(id).map_or(0, |s| s.user + if admin_ids.contains(id) { s.admin } else { 0 });
                let skipped = match id.as_str() {
                    "temp" => FILES_IN_USE,
                    _ => 0,
                };
                CleanupResult { id: id.clone(), tally: Tally { bytes, files: bytes / (256 * 1024) + 3, skipped, recycled: 0 }, error: None }
            })
            .collect();
        state.cleaned.extend(ids.iter().filter_map(|id| spot(id)).map(|s| s.id));
        state.free_space += results.iter().map(|r| r.tally.bytes).sum::<u64>();
        (results, None)
    }

    fn analyze_debloat(&self, catalog: &debloat::Catalog) -> HashMap<String, ItemState> {
        pause(STEP);
        let state = self.state();
        catalog.items.iter().map(|i| (i.id.clone(), state.debloat.get(&i.id).copied().unwrap_or(ItemState::Absent))).collect()
    }

    fn run_debloat(&self, catalog: &debloat::Catalog, ids: &[String], action: debloat::Action, _t: &Texts) -> (Vec<debloat::Outcome>, Option<String>) {
        pause(LONG_STEP);
        let mut state = self.state();
        for item in catalog.items.iter().filter(|i| ids.contains(&i.id)) {
            let after = match (action, item.can_undo()) {
                (debloat::Action::Apply, true) => ItemState::Applied,
                (debloat::Action::Apply, false) => ItemState::Absent,
                (debloat::Action::Undo, _) => ItemState::NotApplied,
            };
            state.debloat.insert(item.id.clone(), after);
        }
        let outcomes = ids.iter().map(|id| debloat::Outcome { id: id.clone(), failures: Vec::new() }).collect();
        (outcomes, None)
    }

    fn check_drivers(&self, progress: &dyn Fn(drivers::Step)) -> drivers::Check {
        progress(drivers::Step::Graphics);
        pause(STEP);
        let gpu = Gpu {
            name: GPU_NAME.into(),
            vendor: Vendor::Amd,
            driver_version: GPU_DRIVER.into(),
            driver_date: GPU_DRIVER_DATE.into(),
            software_version: Some(GPU_SOFTWARE.into()),
        };
        progress(drivers::Step::WindowsUpdate);
        pause(LONG_STEP);
        let state = self.state();
        let updates = UPDATES
            .iter()
            .filter(|(id, ..)| !state.installed_updates.contains(id))
            .map(|(id, title, provider, class, date, bytes)| Update {
                id: id.to_string(),
                title: title.to_string(),
                provider: provider.to_string(),
                device_class: class.to_string(),
                date: date.to_string(),
                bytes: *bytes,
            })
            .collect();
        drivers::Check { gpus: vec![(gpu, GpuUpdate::UpToDate)], updates: Ok(updates) }
    }

    fn install_drivers(&self, ids: &[String], restore_point: bool, _t: &Texts) -> Result<InstallReport, String> {
        pause(LONG_STEP * 2);
        let mut state = self.state();
        let chosen: Vec<&'static str> = UPDATES.iter().map(|(id, ..)| *id).filter(|id| ids.iter().any(|chosen| chosen == id)).collect();
        state.installed_updates.extend(&chosen);
        Ok(InstallReport {
            restore_point: restore_point.then_some(true),
            reboot: !chosen.is_empty(),
            results: chosen.iter().map(|id| Installed { id: id.to_string(), code: UPDATE_SUCCEEDED }).collect(),
        })
    }

    fn run_vendor_installer(&self, _address: &str) -> Result<(), InstallerError> {
        Err(InstallerError::NotStarted)
    }

    fn shell_open(&self, _target: &str) -> bool {
        false
    }

    fn mark_window(&self) -> Option<watcher::Marker> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{self, Language};

    fn english() -> &'static Texts {
        i18n::texts(Language::En)
    }

    #[test]
    fn invented_ids_exist_in_the_catalogs() {
        let categories = cleanup::builtin_catalog();
        for spot in &SPOTS {
            assert!(categories.categories.iter().any(|c| c.id == spot.id), "unknown cleanup category {}", spot.id);
        }
        let items = debloat::catalog();
        for id in DEBLOAT_APPLIED.iter().chain(&DEBLOAT_PARTIAL).chain(&DEBLOAT_ABSENT) {
            assert!(items.items.iter().any(|i| i.id == *id), "unknown decrapify item {id}");
        }
        assert!(UPDATES.iter().all(|(id, ..)| id.len() == 36));
    }

    #[test]
    fn cleaned_categories_are_gone_and_free_space_grows() {
        let demo = Demo::new();
        let t = english();
        let before = demo.analyze_cleanup(t, &|_| {});
        let temp = before.iter().find(|a| a.id == "temp").unwrap();
        assert_eq!(temp.user_bytes, 1840 * MB);
        let (results, warning) = demo.clean(&["temp".into(), "windows-temp".into()], &["windows-temp".into()], false, t, &|_| {});
        assert!(warning.is_none());
        assert_eq!(results.iter().map(|r| r.tally.bytes).sum::<u64>(), 1840 * MB + 640 * MB);
        assert_eq!(demo.free_space(), Some(FREE_SPACE + 1840 * MB + 640 * MB));
        let after = demo.analyze_cleanup(t, &|_| {});
        assert!(!after.iter().find(|a| a.id == "temp").unwrap().has_content());
        assert!(!demo.measure_system(t).unwrap().contains_key("windows-temp"));
    }

    #[test]
    fn closing_a_blocker_unblocks_its_category() {
        let demo = Demo::new();
        let t = english();
        let chrome = |demo: &Demo| demo.analyze_cleanup(t, &|_| {}).into_iter().find(|a| a.id == "chrome").unwrap();
        assert_eq!(chrome(&demo).blockers, ["Google Chrome"]);
        let program = ProgramConfig { name: "Google Chrome".into(), processes: vec!["chrome".into()], force: Force::Never, enabled: true };
        let items = demo.close_programs(&[program], t);
        assert_eq!(items.len(), 1);
        assert!(chrome(&demo).blockers.is_empty());
    }

    #[test]
    fn an_editor_with_unsaved_work_stays_open_unless_forced() {
        let demo = Demo::new();
        let t = english();
        let editor = |force| ProgramConfig { name: "Visual Studio Code".into(), processes: vec!["Code".into()], force, enabled: true };
        let kept = demo.close_programs(&[editor(Force::Never)], t);
        assert_eq!(kept[0].value, t.still_open);
        let forced = demo.close_programs(&[editor(Force::Always)], t);
        assert_eq!(forced[0].value, t.closed);
    }

    #[test]
    fn decrapify_changes_are_remembered() {
        let demo = Demo::new();
        let t = english();
        let catalog = debloat::catalog();
        let app = catalog.items.iter().find(|i| !i.can_undo()).unwrap().id.clone();
        let setting = catalog.items.iter().find(|i| i.can_undo() && !DEBLOAT_APPLIED.contains(&i.id.as_str())).unwrap().id.clone();
        demo.run_debloat(&catalog, &[app.clone(), setting.clone()], debloat::Action::Apply, t);
        let states = demo.analyze_debloat(&catalog);
        assert_eq!(states[&app], ItemState::Absent);
        assert_eq!(states[&setting], ItemState::Applied);
        demo.run_debloat(&catalog, &[setting.clone()], debloat::Action::Undo, t);
        assert_eq!(demo.analyze_debloat(&catalog)[&setting], ItemState::NotApplied);
    }

    #[test]
    fn installed_driver_updates_are_no_longer_offered() {
        let demo = Demo::new();
        let t = english();
        let report = demo.install_drivers(&[UPDATES[0].0.into()], true, t).unwrap();
        assert_eq!(report.restore_point, Some(true));
        assert!(report.results.iter().all(Installed::succeeded));
        let offered = demo.check_drivers(&|_| {}).updates.unwrap();
        assert_eq!(offered.len(), UPDATES.len() - 1);
    }
}
