//! What the window asks of the computer. `Windows` does it for real; `demo::Demo` answers with invented data.

use std::collections::HashMap;

use crate::admin;
use crate::cleanup::{self, Analysis, CleanupResult};
use crate::debloat::{self, ItemState};
use crate::drivers;
use crate::eco_mode;
use crate::game_mode::{self, Activation, Item};
use crate::games::{self, Game};
use crate::i18n::Texts;
use crate::storage::{Config, ProgramConfig, Session};
use crate::system;
use crate::watcher;

pub trait Backend: Send + Sync {
    /// Free space on drive C:.
    fn free_space(&self) -> Option<u64>;
    /// Game Mode status items and the games that can be launched.
    fn overview(&self, config: &Config, t: &Texts) -> (Vec<Item>, Vec<Game>);
    fn eco_overview(&self, config: &Config, t: &Texts) -> Vec<Item>;
    /// Open programs that could be added to the list, as (process, window title).
    fn programs_to_add(&self, config: &Config) -> Vec<(String, String)>;
    fn activate(&self, config: &Config, game: Option<&Game>, t: &Texts, progress: &dyn Fn(&str)) -> Activation;
    fn activate_eco(&self, config: &Config, t: &Texts, progress: &dyn Fn(&str)) -> Activation;
    /// Ends a session already claimed from storage and records it in the history.
    fn deactivate(&self, session: &Session, reopen: bool, t: &Texts) -> Vec<Item>;
    fn close_programs(&self, programs: &[ProgramConfig], t: &Texts) -> Vec<Item>;
    fn analyze_cleanup(&self, t: &Texts, progress: &dyn Fn(&str)) -> Vec<Analysis>;
    /// Bytes of the admin-only part of each category, by id; the error is ready to show.
    fn measure_system(&self, t: &Texts) -> Result<HashMap<String, u64>, String>;
    /// Cleans the chosen categories; `admin_ids` are the ones with system targets. The warning is ready to show.
    fn clean(&self, ids: &[String], admin_ids: &[String], recycle_folders: bool, t: &Texts, progress: &dyn Fn(&str)) -> (Vec<CleanupResult>, Option<String>);
    fn analyze_debloat(&self, catalog: &debloat::Catalog) -> HashMap<String, ItemState>;
    /// Applies or undoes the chosen items. The warning is ready to show.
    fn run_debloat(&self, catalog: &debloat::Catalog, ids: &[String], action: debloat::Action, t: &Texts) -> (Vec<debloat::Outcome>, Option<String>);
    fn check_drivers(&self, progress: &dyn Fn(drivers::Step)) -> drivers::Check;
    fn install_drivers(&self, ids: &[String], restore_point: bool, t: &Texts) -> Result<drivers::InstallReport, String>;
    fn run_vendor_installer(&self, address: &str) -> Result<(), drivers::InstallerError>;
    /// Opens a file, folder or address with its default program.
    fn shell_open(&self, target: &str) -> bool;
    /// Tells the watcher that the window is open.
    fn mark_window(&self) -> Option<watcher::Marker>;
}

/// The real computer.
pub struct Windows;

impl Backend for Windows {
    fn free_space(&self) -> Option<u64> {
        system::free_space("C:\\")
    }

    fn overview(&self, config: &Config, t: &Texts) -> (Vec<Item>, Vec<Game>) {
        (game_mode::overview(config, t), games::installed(config))
    }

    fn eco_overview(&self, config: &Config, t: &Texts) -> Vec<Item> {
        eco_mode::overview(config, t)
    }

    fn programs_to_add(&self, config: &Config) -> Vec<(String, String)> {
        game_mode::programs_to_add(config)
    }

    fn activate(&self, config: &Config, game: Option<&Game>, t: &Texts, progress: &dyn Fn(&str)) -> Activation {
        game_mode::activate(config, game, t, progress)
    }

    fn activate_eco(&self, config: &Config, t: &Texts, progress: &dyn Fn(&str)) -> Activation {
        eco_mode::activate(config, t, progress)
    }

    fn deactivate(&self, session: &Session, reopen: bool, t: &Texts) -> Vec<Item> {
        game_mode::deactivate(session, reopen, t)
    }

    fn close_programs(&self, programs: &[ProgramConfig], t: &Texts) -> Vec<Item> {
        game_mode::close_programs(programs).iter().map(|r| r.item(t)).collect()
    }

    fn analyze_cleanup(&self, t: &Texts, progress: &dyn Fn(&str)) -> Vec<Analysis> {
        cleanup::analyze(t, progress)
    }

    fn measure_system(&self, t: &Texts) -> Result<HashMap<String, u64>, String> {
        admin::measure_system().map_err(|error| t.admin_error(error, t.permission_denied_measure))
    }

    /// Cleans the user targets in this process, then the system targets through one elevated run.
    fn clean(&self, ids: &[String], admin_ids: &[String], recycle_folders: bool, t: &Texts, progress: &dyn Fn(&str)) -> (Vec<CleanupResult>, Option<String>) {
        let mut by_id: HashMap<String, CleanupResult> = cleanup::clean(ids, false, recycle_folders, t, progress).into_iter().map(|r| (r.id.clone(), r)).collect();
        let mut warning = None;
        if !admin_ids.is_empty() {
            progress(t.system_items_waiting);
            match admin::clean_system(admin_ids, recycle_folders, t.language) {
                Ok(admin_results) => {
                    for r in admin_results {
                        let entry = by_id.entry(r.id.clone()).or_insert_with(|| CleanupResult { id: r.id.clone(), ..Default::default() });
                        entry.tally.add(r.tally);
                        if r.error.is_some() {
                            entry.error = r.error;
                        }
                    }
                }
                Err(error) => warning = Some(t.admin_error(error, t.permission_denied_clean)),
            }
        }
        (ids.iter().filter_map(|id| by_id.remove(id)).collect(), warning)
    }

    fn analyze_debloat(&self, catalog: &debloat::Catalog) -> HashMap<String, ItemState> {
        debloat::analyze(catalog)
    }

    /// Changes the user's own settings and apps in this process, then the rest through one elevated run.
    fn run_debloat(&self, catalog: &debloat::Catalog, ids: &[String], action: debloat::Action, t: &Texts) -> (Vec<debloat::Outcome>, Option<String>) {
        let needs_admin = catalog.items.iter().any(|i| ids.contains(&i.id) && i.needs_admin());
        let mut outcomes = debloat::run(catalog, ids, action, false);
        let mut warning = None;
        if needs_admin {
            match admin::debloat_system(ids, action) {
                Ok(elevated) => {
                    for result in elevated {
                        if let Some(outcome) = outcomes.iter_mut().find(|o| o.id == result.id) {
                            outcome.failures.extend(result.failures);
                        }
                    }
                }
                Err(error) => warning = Some(t.admin_error(error, t.permission_denied_debloat)),
            }
        }
        (outcomes, warning)
    }

    fn check_drivers(&self, progress: &dyn Fn(drivers::Step)) -> drivers::Check {
        drivers::check(progress)
    }

    /// Installs the chosen Windows Update drivers through one elevated run.
    fn install_drivers(&self, ids: &[String], restore_point: bool, t: &Texts) -> Result<drivers::InstallReport, String> {
        match admin::install_drivers(ids, restore_point) {
            Ok(report) => report.map_err(|error| t.windows_update_failed(&error)),
            Err(error) => Err(t.admin_error(error, t.permission_denied_drivers)),
        }
    }

    fn run_vendor_installer(&self, address: &str) -> Result<(), drivers::InstallerError> {
        drivers::run_amd_installer(address, &admin::exchange_dir())
    }

    fn shell_open(&self, target: &str) -> bool {
        system::shell_open(target)
    }

    fn mark_window(&self) -> Option<watcher::Marker> {
        watcher::mark_window()
    }
}
