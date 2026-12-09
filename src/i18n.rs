//! Interface languages: every text shown to the user, in Brazilian Portuguese and English.

use serde::{Deserialize, Serialize};

use crate::admin::AdminError;
use crate::cleanup::{CustomProblem, Group};
use crate::debloat::{Failure, Section};
use crate::drivers::InstallerError;
use crate::storage::{HistoryDate, HistoryKind, LanguageChoice, Launcher, Stamp, Summary, format_duration};
use crate::system::{self, PowerMode, RecycleError, ServiceError};

const LANG_PORTUGUESE: u16 = 0x16;
const PRIMARY_LANGUAGE_MASK: u16 = 0x3FF;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    PtBr,
    En,
}

/// The language to show: the chosen one, or Portuguese when Windows is in Portuguese and English otherwise.
pub fn resolve(choice: LanguageChoice) -> Language {
    match choice {
        LanguageChoice::System => match system::user_ui_language() & PRIMARY_LANGUAGE_MASK {
            LANG_PORTUGUESE => Language::PtBr,
            _ => Language::En,
        },
        LanguageChoice::PortugueseBrazil => Language::PtBr,
        LanguageChoice::English => Language::En,
    }
}

pub fn texts(language: Language) -> &'static Texts {
    match language {
        Language::PtBr => &PT_BR,
        Language::En => &EN,
    }
}

pub fn texts_for(choice: LanguageChoice) -> &'static Texts {
    texts(resolve(choice))
}

/// Catalog text: one string per language, or a single string used in every language.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum LocalizedText {
    Translated {
        #[serde(rename = "pt-BR")]
        pt_br: String,
        en: String,
    },
    Same(String),
}

impl LocalizedText {
    pub fn get(&self, language: Language) -> &str {
        match (self, language) {
            (LocalizedText::Translated { pt_br, .. }, Language::PtBr) => pt_br,
            (LocalizedText::Translated { en, .. }, Language::En) => en,
            (LocalizedText::Same(text), _) => text,
        }
    }

    #[cfg(test)]
    pub fn is_translated(&self) -> bool {
        matches!(self, LocalizedText::Translated { .. })
    }
}

impl Default for LocalizedText {
    fn default() -> Self {
        LocalizedText::Same(String::new())
    }
}

/// Fixed texts of one language. Texts with numbers or names are the methods below.
pub struct Texts {
    pub language: Language,

    pub game_mode: &'static str,
    pub cleanup: &'static str,
    pub history: &'static str,
    pub settings: &'static str,
    pub drive_c: &'static str,
    pub demo_tag: &'static str,

    pub game_mode_subtitle: &'static str,
    pub preparing_subtitle: &'static str,
    pub restoring_subtitle: &'static str,
    pub reopening_programs: &'static str,
    pub status_section: &'static str,
    pub refresh: &'static str,
    pub checking: &'static str,
    pub close_programs_section: &'static str,
    pub remove: &'static str,
    pub add_open_program: &'static str,
    pub no_other_windows: &'static str,
    pub choose_program: &'static str,
    pub system_section: &'static str,
    pub shutdown_wsl: &'static str,
    pub best_performance: &'static str,
    pub reopen_on_exit: &'static str,
    pub launch_game_section: &'static str,
    pub no_game: &'static str,
    pub activate: &'static str,
    pub active_tag: &'static str,
    pub no_game_chosen: &'static str,
    pub keep_open: &'static str,
    pub what_was_done: &'static str,
    pub session_resumed: &'static str,
    pub deactivate: &'static str,
    pub finished_subtitle: &'static str,
    pub on_exit_section: &'static str,
    pub nothing_restored: &'static str,
    pub back: &'static str,
    pub step_preparing: &'static str,
    pub step_closing: &'static str,
    pub step_wsl: &'static str,
    pub step_power: &'static str,
    pub step_game: &'static str,

    pub closed: &'static str,
    pub could_not_close: &'static str,
    pub close_manually: &'static str,
    pub still_open: &'static str,
    pub maybe_unsaved: &'static str,
    pub wsl_running: &'static str,
    pub wsl_off: &'static str,
    pub wsl_kept_running: &'static str,
    pub wsl_did_not_stop: &'static str,
    pub wsl_shutdown_hint: &'static str,
    pub charger: &'static str,
    pub plugged_in: &'static str,
    pub unplugged: &'static str,
    pub plug_in: &'static str,
    pub power_mode: &'static str,
    pub limited_by_saver: &'static str,
    pub turn_off_saver: &'static str,
    pub could_not_set_best: &'static str,
    pub unknown: &'static str,
    pub could_not_restore: &'static str,
    pub power_settings_hint: &'static str,
    pub lenovo_mode: &'static str,
    pub lenovo_adaptive: &'static str,
    pub lenovo_performance: &'static str,
    pub lenovo_battery_saving: &'static str,
    pub lenovo_check: &'static str,
    pub lenovo_select_performance: &'static str,
    pub lenovo_back_to_adaptive: &'static str,
    pub available_memory: &'static str,
    pub low_memory: &'static str,
    pub laptop_screen: &'static str,
    pub external_monitor: &'static str,
    pub primary_screen: &'static str,
    pub second_screen_only: &'static str,
    pub open: &'static str,
    pub close_if_not_monitoring: &'static str,
    pub heavy_programs: &'static str,
    pub none_open: &'static str,
    pub game: &'static str,
    pub reopened: &'static str,
    pub not_reopened: &'static str,
    pub open_manually: &'static str,

    pub cleanup_subtitle: &'static str,
    pub cleanup_intro: &'static str,
    pub analyze: &'static str,
    pub waiting_for_admin: &'static str,
    pub found: &'static str,
    pub analyze_again: &'static str,
    pub measure_system: &'static str,
    pub asks_for_admin: &'static str,
    pub tag_admin: &'static str,
    pub tag_slow: &'static str,
    pub tag_caution: &'static str,
    pub close_now: &'static str,
    pub selected: &'static str,
    pub plus_system: &'static str,
    pub clean_selected: &'static str,
    pub freed: &'static str,
    pub nothing_removed: &'static str,
    pub system_items_waiting: &'static str,
    pub open_programs: &'static str,
    pub permission_denied_measure: &'static str,
    pub permission_denied_clean: &'static str,
    pub admin_no_result: &'static str,

    pub history_subtitle: &'static str,
    pub history_empty: &'static str,

    pub settings_subtitle: &'static str,
    pub theme_section: &'static str,
    pub follow_windows: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub language_section: &'static str,
    pub selection_remembered: &'static str,
    pub reset_selection: &'static str,
    pub recycle_folders: &'static str,
    pub recycle_folders_hint: &'static str,
    pub custom_rules_hint: &'static str,
    pub open_rules_file: &'static str,
    pub add_game_exe: &'static str,
    pub pick_game_title: &'static str,
    pub programs_filter: &'static str,
    pub debloat: &'static str,
    pub debloat_subtitle: &'static str,
    pub debloat_intro: &'static str,
    pub checking_windows: &'static str,
    pub applying_changes: &'static str,
    pub apply_selected: &'static str,
    pub undo: &'static str,
    pub tag_done: &'static str,
    pub tag_partly: &'static str,
    pub tag_uninstalled: &'static str,
    pub reinstall_from_store: &'static str,
    pub debloat_done: &'static str,
    pub permission_denied_debloat: &'static str,
    pub minimize: &'static str,
    pub close_window: &'static str,
    pub export_report: &'static str,
    pub report_title: &'static str,
    pub save_report_title: &'static str,
    pub text_filter: &'static str,
    pub open_file: &'static str,

    pub eco_mode: &'static str,
    pub eco_mode_subtitle: &'static str,
    pub activate_eco: &'static str,
    pub deactivate_eco: &'static str,
    pub eco_programs_hint: &'static str,
    pub eco_power_efficiency: &'static str,
    pub eco_energy_saver: &'static str,
    pub eco_lower_refresh: &'static str,
    pub eco_end_when_plugged: &'static str,
    pub eco_reopen_on_exit: &'static str,
    pub eco_on_battery: &'static str,
    pub eco_waiting_unplug: &'static str,
    pub eco_manual: &'static str,
    pub energy_saver: &'static str,
    pub saver_on: &'static str,
    pub saver_only_on_battery: &'static str,
    pub could_not_set_efficiency: &'static str,
    pub brightness: &'static str,
    pub brightness_hint: &'static str,
    pub could_not_change: &'static str,
    pub restored: &'static str,
    pub lenovo_select_battery: &'static str,
    pub step_screen: &'static str,

    pub drivers: &'static str,
    pub drivers_subtitle: &'static str,
    pub drivers_intro: &'static str,
    pub check_drivers: &'static str,
    pub check_again: &'static str,
    pub checking_graphics: &'static str,
    pub checking_windows_update: &'static str,
    pub installing_drivers: &'static str,
    pub downloading_installer: &'static str,
    pub graphics_section: &'static str,
    pub windows_update_section: &'static str,
    pub tag_up_to_date: &'static str,
    pub download_and_install: &'static str,
    pub open_vendor_page: &'static str,
    pub no_driver_updates: &'static str,
    pub no_graphics_card: &'static str,
    pub restore_point: &'static str,
    pub install_selected: &'static str,
    pub tag_firmware: &'static str,
    pub firmware_hint: &'static str,
    pub tag_installed: &'static str,
    pub restart_needed: &'static str,
    pub restore_point_failed: &'static str,
    pub permission_denied_drivers: &'static str,
    pub installer_started: &'static str,
    pub installer_not_signed: &'static str,
    pub installer_not_started: &'static str,
}

impl Texts {
    pub fn free_space(&self, size: &str) -> String {
        match self.language {
            Language::PtBr => format!("{size} livres"),
            Language::En => format!("{size} free"),
        }
    }

    pub fn game_running(&self, game: &str) -> String {
        match self.language {
            Language::PtBr => format!("{game} em execução. O Modo Jogo encerra sozinho quando o jogo fechar."),
            Language::En => format!("{game} is running. Game Mode ends by itself when the game closes."),
        }
    }

    pub fn waiting_for_game(&self, game: &str) -> String {
        match self.language {
            Language::PtBr => format!("Aguardando {game} abrir."),
            Language::En => format!("Waiting for {game} to start."),
        }
    }

    pub fn window_closes_in(&self, seconds: u64, mode: &str) -> String {
        match self.language {
            Language::PtBr => format!("Esta janela fecha em {seconds} s para liberar memória. O {mode} continua ativo."),
            Language::En => format!("This window closes in {seconds} s to free memory. {mode} stays on."),
        }
    }

    pub fn other_mode_active(&self, mode: &str) -> String {
        match self.language {
            Language::PtBr => format!("O {mode} está ativo. Encerre-o antes de usar este modo."),
            Language::En => format!("{mode} is on. End it before using this mode."),
        }
    }

    pub fn go_to(&self, page: &str) -> String {
        match self.language {
            Language::PtBr => format!("Ir para {page}"),
            Language::En => format!("Go to {page}"),
        }
    }

    pub fn can_lower_to(&self, hz: u32) -> String {
        match self.language {
            Language::PtBr => format!("pode baixar para {hz} Hz"),
            Language::En => format!("can go down to {hz} Hz"),
        }
    }

    pub fn dim_screen_to(&self, percent: u8) -> String {
        match self.language {
            Language::PtBr => format!("Reduzir o brilho para {percent}%"),
            Language::En => format!("Lower the brightness to {percent}%"),
        }
    }

    pub fn driver_packages(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 pacote antigo".to_string(),
            (Language::PtBr, n) => format!("{n} pacotes antigos"),
            (Language::En, 1) => "1 old package".to_string(),
            (Language::En, n) => format!("{n} old packages"),
        }
    }

    pub fn driver_in_use(&self, driver: &str) -> String {
        match self.language {
            Language::PtBr => format!("o Windows não removeu {driver}, que ainda está em uso"),
            Language::En => format!("Windows did not remove {driver}, which is still in use"),
        }
    }

    pub fn driver_version(&self, version: &str, date: &str) -> String {
        format!("Driver {version}  ·  {date}")
    }

    pub fn version_available(&self, version: &str) -> String {
        match self.language {
            Language::PtBr => format!("{version} disponível"),
            Language::En => format!("{version} available"),
        }
    }

    pub fn windows_update_failed(&self, error: &str) -> String {
        match self.language {
            Language::PtBr => format!("Não foi possível consultar o Windows Update: {error}"),
            Language::En => format!("Could not ask Windows Update: {error}"),
        }
    }

    pub fn vendor_check_failed(&self, error: &str) -> String {
        match self.language {
            Language::PtBr => format!("não foi possível consultar o fabricante: {error}"),
            Language::En => format!("could not check the vendor: {error}"),
        }
    }

    pub fn installer_error(&self, error: &InstallerError) -> String {
        match (self.language, error) {
            (Language::PtBr, InstallerError::Download(e)) => format!("Não foi possível baixar o instalador: {e}"),
            (Language::En, InstallerError::Download(e)) => format!("Could not download the installer: {e}"),
            (_, InstallerError::NotSigned) => self.installer_not_signed.to_string(),
            (_, InstallerError::NotStarted) => self.installer_not_started.to_string(),
        }
    }

    pub fn drivers_installed(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 driver instalado.".to_string(),
            (Language::PtBr, n) => format!("{n} drivers instalados."),
            (Language::En, 1) => "1 driver installed.".to_string(),
            (Language::En, n) => format!("{n} drivers installed."),
        }
    }

    pub fn driver_failed(&self, code: i32) -> String {
        match self.language {
            Language::PtBr => format!("falhou (código {code})"),
            Language::En => format!("failed (code {code})"),
        }
    }

    pub fn ran_in_background(&self, program: &str) -> String {
        match self.language {
            Language::PtBr => format!("rodava em segundo plano; desative isso nas configurações do {program}"),
            Language::En => format!("it was running in the background; turn that off in the {program} settings"),
        }
    }

    pub fn wsl_in_use_by(&self, programs: &str) -> String {
        match self.language {
            Language::PtBr => format!("em uso por {programs}"),
            Language::En => format!("in use by {programs}"),
        }
    }

    pub fn power_mode_name(&self, mode: PowerMode) -> &'static str {
        match (self.language, mode) {
            (Language::PtBr, PowerMode::BestPerformance) => "Melhor desempenho",
            (Language::PtBr, PowerMode::Balanced) => "Equilibrado",
            (Language::PtBr, PowerMode::BestEfficiency) => "Melhor eficiência de energia",
            (Language::PtBr, PowerMode::Unknown) => "desconhecido",
            (Language::En, PowerMode::BestPerformance) => "Best performance",
            (Language::En, PowerMode::Balanced) => "Balanced",
            (Language::En, PowerMode::BestEfficiency) => "Best power efficiency",
            (Language::En, PowerMode::Unknown) => "unknown",
        }
    }

    pub fn could_not_launch(&self, launcher: Launcher) -> &'static str {
        match (self.language, launcher) {
            (Language::PtBr, Launcher::Steam) => "não foi possível abrir pela Steam",
            (Language::PtBr, Launcher::Epic) => "não foi possível abrir pela Epic Games",
            (Language::PtBr, Launcher::Gog) => "não foi possível abrir o executável do jogo da GOG",
            (Language::PtBr, Launcher::Ea) => "não foi possível abrir o executável do jogo da EA",
            (Language::PtBr, Launcher::BattleNet) => "não foi possível abrir pela Battle.net",
            (Language::PtBr, Launcher::Xbox) => "não foi possível abrir pelo app Xbox",
            (Language::PtBr, Launcher::Custom) => "não foi possível abrir o executável escolhido",
            (Language::En, Launcher::Steam) => "could not be launched through Steam",
            (Language::En, Launcher::Epic) => "could not be launched through Epic Games",
            (Language::En, Launcher::Gog) => "could not start the GOG game executable",
            (Language::En, Launcher::Ea) => "could not start the EA game executable",
            (Language::En, Launcher::BattleNet) => "could not be launched through Battle.net",
            (Language::En, Launcher::Xbox) => "could not be launched through the Xbox app",
            (Language::En, Launcher::Custom) => "could not start the chosen executable",
        }
    }

    pub fn use_own_settings(&self, game: &str) -> String {
        match self.language {
            Language::PtBr => format!("Usar configurações próprias para {game}"),
            Language::En => format!("Use separate settings for {game}"),
        }
    }

    pub fn profile_applies_to(&self, game: &str) -> String {
        match self.language {
            Language::PtBr => format!("Estas opções valem só para {game}."),
            Language::En => format!("These options only apply to {game}."),
        }
    }

    pub fn launcher_name(&self, launcher: Launcher) -> &'static str {
        match (self.language, launcher) {
            (_, Launcher::Steam) => "Steam",
            (_, Launcher::Epic) => "Epic Games",
            (_, Launcher::Gog) => "GOG",
            (_, Launcher::Ea) => "EA app",
            (_, Launcher::BattleNet) => "Battle.net",
            (_, Launcher::Xbox) => "Xbox",
            (Language::PtBr, Launcher::Custom) => "executável",
            (Language::En, Launcher::Custom) => "executable",
        }
    }

    pub fn power_back_to(&self, mode: &str) -> String {
        match self.language {
            Language::PtBr => format!("voltou para {mode}"),
            Language::En => format!("back to {mode}"),
        }
    }

    pub fn screen_mode(&self, width: u32, height: u32, hz: u32, primary: bool) -> String {
        match primary {
            true => format!("{width}x{height}, {hz} Hz · {}", self.primary_screen),
            false => format!("{width}x{height}, {hz} Hz"),
        }
    }

    pub fn supports_hz(&self, hz: u32) -> String {
        match self.language {
            Language::PtBr => format!("suporta {hz} Hz: Configurações > Sistema > Tela > Tela avançada"),
            Language::En => format!("supports {hz} Hz: Settings > System > Display > Advanced display"),
        }
    }

    pub fn analyzing(&self, item: &str) -> String {
        match self.language {
            Language::PtBr => format!("Analisando {item}…"),
            Language::En => format!("Analyzing {item}…"),
        }
    }

    pub fn cleaning(&self, item: &str) -> String {
        match self.language {
            Language::PtBr => format!("Limpando {item}…"),
            Language::En => format!("Cleaning {item}…"),
        }
    }

    pub fn group(&self, group: Group) -> &'static str {
        match (self.language, group) {
            (Language::PtBr, Group::System) => "Sistema",
            (Language::PtBr, Group::Programs) => "Programas",
            (Language::PtBr, Group::Leftovers) => "Restos",
            (Language::PtBr, Group::Custom) => "Suas regras",
            (Language::PtBr, Group::Caution) => "Atenção",
            (Language::En, Group::System) => "System",
            (Language::En, Group::Programs) => "Programs",
            (Language::En, Group::Leftovers) => "Leftovers",
            (Language::En, Group::Custom) => "Your rules",
            (Language::En, Group::Caution) => "Caution",
        }
    }

    pub fn report_file_name(&self, stamp: &Stamp) -> String {
        let Stamp { year, month, day, hour, minute } = *stamp;
        match self.language {
            Language::PtBr => format!("relatorio-limpeza-{year}-{month:02}-{day:02}-{hour:02}{minute:02}.txt"),
            Language::En => format!("cleanup-report-{year}-{month:02}-{day:02}-{hour:02}{minute:02}.txt"),
        }
    }

    pub fn report_saved(&self, path: &str) -> String {
        match self.language {
            Language::PtBr => format!("Relatório salvo em {path}."),
            Language::En => format!("Report saved to {path}."),
        }
    }

    pub fn could_not_save(&self, error: &str) -> String {
        match self.language {
            Language::PtBr => format!("Não foi possível salvar o relatório: {error}"),
            Language::En => format!("Could not save the report: {error}"),
        }
    }

    pub fn could_not_open(&self, target: &str) -> String {
        match self.language {
            Language::PtBr => format!("não foi possível abrir {target}"),
            Language::En => format!("could not open {target}"),
        }
    }

    pub fn debloat_section(&self, section: Section) -> &'static str {
        match (self.language, section) {
            (Language::PtBr, Section::DataCollection) => "Coleta de dados",
            (Language::PtBr, Section::Ads) => "Propaganda e sugestões",
            (Language::PtBr, Section::Ai) => "IA",
            (Language::PtBr, Section::Background) => "Segundo plano",
            (Language::PtBr, Section::Apps) => "Apps que vieram de brinde",
            (Language::En, Section::DataCollection) => "Data collection",
            (Language::En, Section::Ads) => "Ads and suggestions",
            (Language::En, Section::Ai) => "AI",
            (Language::En, Section::Background) => "Background",
            (Language::En, Section::Apps) => "Bundled apps",
        }
    }

    pub fn debloat_failure(&self, failure: &Failure) -> String {
        let task_name = |path: &str| path.rsplit('\\').next().unwrap_or(path).to_string();
        match (self.language, failure) {
            (Language::PtBr, Failure::Service { name, code }) => format!("não foi possível mudar o serviço {name} ({code})"),
            (Language::PtBr, Failure::Task { path }) => format!("não foi possível mudar a tarefa {}", task_name(path)),
            (Language::PtBr, Failure::Registry { value, error }) => format!("não foi possível gravar {value}: {error}"),
            (Language::PtBr, Failure::App { package }) => format!("{package} continua instalado"),
            (Language::En, Failure::Service { name, code }) => format!("could not change the service {name} ({code})"),
            (Language::En, Failure::Task { path }) => format!("could not change the task {}", task_name(path)),
            (Language::En, Failure::Registry { value, error }) => format!("could not write {value}: {error}"),
            (Language::En, Failure::App { package }) => format!("{package} is still installed"),
        }
    }

    pub fn items_count(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 item".to_string(),
            (Language::PtBr, n) => format!("{n} itens"),
            (Language::En, 1) => "1 item".to_string(),
            (Language::En, n) => format!("{n} items"),
        }
    }

    pub fn custom_rules_count(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 0) => "Nenhuma regra personalizada.".to_string(),
            (Language::PtBr, 1) => "1 regra personalizada carregada.".to_string(),
            (Language::PtBr, n) => format!("{n} regras personalizadas carregadas."),
            (Language::En, 0) => "No custom rules.".to_string(),
            (Language::En, 1) => "1 custom rule loaded.".to_string(),
            (Language::En, n) => format!("{n} custom rules loaded."),
        }
    }

    pub fn custom_problem(&self, problem: &CustomProblem) -> String {
        match (self.language, problem) {
            (Language::PtBr, CustomProblem::Unreadable(e)) => format!("não foi possível ler o arquivo: {e}"),
            (Language::PtBr, CustomProblem::Invalid(e)) => format!("arquivo inválido: {e}"),
            (Language::PtBr, CustomProblem::DuplicateId(id)) => format!("{id}: já existe uma categoria com esse id"),
            (Language::PtBr, CustomProblem::NeedsAdmin(id)) => format!("{id}: regras personalizadas não podem usar \"admin\""),
            (Language::PtBr, CustomProblem::UnsupportedMode(id)) => format!("{id}: modo não permitido em regras personalizadas"),
            (Language::En, CustomProblem::Unreadable(e)) => format!("could not read the file: {e}"),
            (Language::En, CustomProblem::Invalid(e)) => format!("invalid file: {e}"),
            (Language::En, CustomProblem::DuplicateId(id)) => format!("{id}: a category with this id already exists"),
            (Language::En, CustomProblem::NeedsAdmin(id)) => format!("{id}: custom rules cannot use \"admin\""),
            (Language::En, CustomProblem::UnsupportedMode(id)) => format!("{id}: this mode is not allowed in custom rules"),
        }
    }

    pub fn close_to_clean(&self, programs: &str) -> String {
        match self.language {
            Language::PtBr => format!("Feche {programs} para limpar."),
            Language::En => format!("Close {programs} to clean."),
        }
    }

    pub fn close_first(&self, programs: &str) -> String {
        match self.language {
            Language::PtBr => format!("feche: {programs}"),
            Language::En => format!("close: {programs}"),
        }
    }

    pub fn kept_in_use(&self, count: u64) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 item em uso foi mantido".to_string(),
            (Language::PtBr, n) => format!("{n} itens em uso foram mantidos"),
            (Language::En, 1) => "1 item in use was kept".to_string(),
            (Language::En, n) => format!("{n} items in use were kept"),
        }
    }

    pub fn sessions(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 sessão".to_string(),
            (Language::PtBr, n) => format!("{n} sessões"),
            (Language::En, 1) => "1 session".to_string(),
            (Language::En, n) => format!("{n} sessions"),
        }
    }

    pub fn stale_extensions(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 extensão desatualizada".to_string(),
            (Language::PtBr, n) => format!("{n} extensões desatualizadas"),
            (Language::En, 1) => "1 outdated extension".to_string(),
            (Language::En, n) => format!("{n} outdated extensions"),
        }
    }

    pub fn categories(&self, count: usize) -> String {
        match (self.language, count) {
            (Language::PtBr, 1) => "1 categoria".to_string(),
            (Language::PtBr, n) => format!("{n} categorias"),
            (Language::En, 1) => "1 category".to_string(),
            (Language::En, n) => format!("{n} categories"),
        }
    }

    pub fn in_recycle_bin(&self, size: &str) -> String {
        match self.language {
            Language::PtBr => format!("{size} na Lixeira"),
            Language::En => format!("{size} in the Recycle Bin"),
        }
    }

    pub fn could_not_recycle(&self, error: RecycleError) -> String {
        match (self.language, error) {
            (Language::PtBr, RecycleError::Declined) => "não foi para a Lixeira e foi mantido".to_string(),
            (Language::PtBr, RecycleError::Failed(code)) => format!("não foi possível mandar para a Lixeira ({code})"),
            (Language::En, RecycleError::Declined) => "did not go to the Recycle Bin and was kept".to_string(),
            (Language::En, RecycleError::Failed(code)) => format!("could not send to the Recycle Bin ({code})"),
        }
    }

    pub fn could_not_empty_recycle_bin(&self, code: i32) -> String {
        match self.language {
            Language::PtBr => format!("não foi possível esvaziar a Lixeira (0x{:08X})", code as u32),
            Language::En => format!("could not empty the Recycle Bin (0x{:08X})", code as u32),
        }
    }

    pub fn could_not_clean(&self, error: &str) -> String {
        match self.language {
            Language::PtBr => format!("não foi possível limpar: {error}"),
            Language::En => format!("could not clean: {error}"),
        }
    }

    pub fn could_not_run_dism(&self, error: &str) -> String {
        match self.language {
            Language::PtBr => format!("não foi possível rodar o DISM: {error}"),
            Language::En => format!("could not run DISM: {error}"),
        }
    }

    pub fn dism_exit_code(&self, code: i32) -> String {
        match self.language {
            Language::PtBr => format!("o DISM terminou com código {code}"),
            Language::En => format!("DISM ended with code {code}"),
        }
    }

    pub fn service_error(&self, service: &str, error: ServiceError) -> String {
        match (self.language, error) {
            (Language::PtBr, ServiceError::NoManager(code)) => format!("sem acesso ao gerenciador de serviços ({code})"),
            (Language::PtBr, ServiceError::Unavailable(code)) => format!("serviço {service} indisponível ({code})"),
            (Language::PtBr, ServiceError::NotChanged(code)) => format!("não foi possível mudar o serviço {service} ({code})"),
            (Language::En, ServiceError::NoManager(code)) => format!("no access to the service manager ({code})"),
            (Language::En, ServiceError::Unavailable(code)) => format!("service {service} unavailable ({code})"),
            (Language::En, ServiceError::NotChanged(code)) => format!("could not change the service {service} ({code})"),
        }
    }

    /// Message for a failed elevated run; `cancelled` is the text for when the user refused the prompt.
    pub fn admin_error(&self, error: AdminError, cancelled: &str) -> String {
        match (self.language, error) {
            (_, AdminError::Cancelled) => cancelled.to_string(),
            (_, AdminError::NoResult) => self.admin_no_result.to_string(),
            (_, AdminError::Io(message)) => message,
            (Language::PtBr, AdminError::RequestFailed(code)) => format!("não foi possível pedir permissão ({code})"),
            (Language::PtBr, AdminError::ExitCode(code)) => format!("o modo administrador terminou com código {code}"),
            (Language::En, AdminError::RequestFailed(code)) => format!("could not ask for permission ({code})"),
            (Language::En, AdminError::ExitCode(code)) => format!("the administrator mode ended with code {code}"),
        }
    }

    pub fn history_kind(&self, kind: HistoryKind) -> &'static str {
        match kind {
            HistoryKind::GameMode => self.game_mode,
            HistoryKind::Cleanup => self.cleanup,
            HistoryKind::EcoMode => self.eco_mode,
        }
    }

    pub fn date(&self, stamp: &Stamp) -> String {
        let Stamp { year, month, day, hour, minute } = *stamp;
        match self.language {
            Language::PtBr => format!("{day:02}/{month:02}/{year} {hour:02}:{minute:02}"),
            Language::En => format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}"),
        }
    }

    pub fn history_date(&self, date: &HistoryDate) -> String {
        match date {
            HistoryDate::Local(stamp) => self.date(stamp),
            HistoryDate::Legacy(text) => text.clone(),
        }
    }

    pub fn history_summary(&self, summary: &Summary) -> String {
        match (self.language, summary) {
            (_, Summary::Cleanup { categories }) => self.categories(*categories),
            (_, Summary::Legacy(text)) => text.clone(),
            (Language::PtBr, Summary::GameMode { game: Some(game), seconds }) => format!("{game} por {}", format_duration(*seconds)),
            (Language::PtBr, Summary::GameMode { game: None, seconds }) => format!("Modo Jogo por {}", format_duration(*seconds)),
            (Language::En, Summary::GameMode { game: Some(game), seconds }) => format!("{game} for {}", format_duration(*seconds)),
            (Language::En, Summary::GameMode { game: None, seconds }) => format!("Game Mode for {}", format_duration(*seconds)),
            (Language::PtBr, Summary::EcoMode { eco_seconds }) => format!("Modo Economia por {}", format_duration(*eco_seconds)),
            (Language::En, Summary::EcoMode { eco_seconds }) => format!("Eco Mode for {}", format_duration(*eco_seconds)),
        }
    }

    /// Human-readable size: "6,4 GB" in Portuguese, "6.4 GB" in English.
    pub fn size(&self, bytes: u64) -> String {
        const KB: f64 = 1024.0;
        let b = bytes as f64;
        let (value, unit, decimals) = match b {
            _ if b >= KB * KB * KB => (b / (KB * KB * KB), "GB", 1),
            _ if b >= KB * KB => (b / (KB * KB), "MB", 0),
            _ if b >= KB => (b / KB, "KB", 0),
            _ => (b, "B", 0),
        };
        let formatted = format!("{value:.decimals$} {unit}");
        match self.language {
            Language::PtBr => formatted.replace('.', ","),
            Language::En => formatted,
        }
    }
}

pub static PT_BR: Texts = Texts {
    language: Language::PtBr,

    game_mode: "Modo Jogo",
    cleanup: "Limpeza",
    history: "Histórico",
    settings: "Configurações",
    drive_c: "DISCO C:",
    demo_tag: "Demo",

    game_mode_subtitle: "Fecha programas pesados, desliga a WSL e ajusta a energia para jogar.",
    preparing_subtitle: "Preparando o computador.",
    restoring_subtitle: "Restaurando o computador.",
    reopening_programs: "Reabrindo programas…",
    status_section: "Estado",
    refresh: "Atualizar",
    checking: "Verificando…",
    close_programs_section: "Fechar programas",
    remove: "Remover",
    add_open_program: "+ Adicionar programa aberto",
    no_other_windows: "Nenhum outro programa com janela aberta.",
    choose_program: "Escolha o programa:",
    system_section: "Sistema",
    shutdown_wsl: "Desligar a WSL",
    best_performance: "Ativar Melhor desempenho",
    reopen_on_exit: "Reabrir programas ao sair do jogo",
    launch_game_section: "Abrir jogo",
    no_game: "Nenhum",
    activate: "Ativar Modo Jogo",
    active_tag: "Ativo",
    no_game_chosen: "Nenhum jogo escolhido. Encerre quando terminar de jogar.",
    keep_open: "Manter aberta",
    what_was_done: "O que foi feito",
    session_resumed: "Sessão retomada depois que o app foi reaberto.",
    deactivate: "Encerrar Modo Jogo",
    finished_subtitle: "Encerrado. O computador voltou ao normal.",
    on_exit_section: "Ao encerrar",
    nothing_restored: "Nada precisou ser restaurado.",
    back: "Voltar",
    step_preparing: "Preparando",
    step_closing: "Fechando programas",
    step_wsl: "Desligando a WSL",
    step_power: "Ajustando energia",
    step_game: "Abrindo o jogo",

    closed: "fechado",
    could_not_close: "não foi possível fechar",
    close_manually: "feche manualmente",
    still_open: "continua aberto",
    maybe_unsaved: "pode haver algo não salvo; feche manualmente",
    wsl_running: "ligada",
    wsl_off: "desligada",
    wsl_kept_running: "mantida ligada",
    wsl_did_not_stop: "não desligou",
    wsl_shutdown_hint: "rode \"wsl --shutdown\" em um terminal",
    charger: "Carregador",
    plugged_in: "conectado",
    unplugged: "desconectado",
    plug_in: "conecte o carregador",
    power_mode: "Modo de energia",
    limited_by_saver: "limitado pela Economia de energia",
    turn_off_saver: "desative a Economia de energia (Win+A)",
    could_not_set_best: "não foi possível ativar Melhor desempenho",
    unknown: "não identificado",
    could_not_restore: "não foi possível restaurar",
    power_settings_hint: "ajuste em Configurações > Sistema > Energia",
    lenovo_mode: "Modo Lenovo",
    lenovo_adaptive: "Energia adaptável",
    lenovo_performance: "Desempenho",
    lenovo_battery_saving: "Economia de bateria",
    lenovo_check: "confira no Lenovo Vantage",
    lenovo_select_performance: "selecione Desempenho no Lenovo Vantage",
    lenovo_back_to_adaptive: "volte para Energia adaptável no Lenovo Vantage",
    available_memory: "Memória disponível",
    low_memory: "pouca memória; feche outros programas",
    laptop_screen: "Tela do notebook",
    external_monitor: "Monitor externo",
    primary_screen: "principal",
    second_screen_only: "para jogar só nele: Win+P > Somente segunda tela",
    open: "aberto",
    close_if_not_monitoring: "feche se não estiver monitorando",
    heavy_programs: "Programas pesados",
    none_open: "nenhum aberto",
    game: "Jogo",
    reopened: "reaberto",
    not_reopened: "não foi reaberto",
    open_manually: "abra manualmente",

    cleanup_subtitle: "Analise o que pode ser removido e marque o que limpar. Nada é apagado sem você confirmar.",
    cleanup_intro: "Arquivos temporários, caches de programas e restos de instalações.",
    analyze: "Analisar",
    waiting_for_admin: "Aguardando a permissão de administrador…",
    found: "Encontrado",
    analyze_again: "Analisar de novo",
    measure_system: "Medir itens do sistema",
    asks_for_admin: "Pede permissão de administrador",
    tag_admin: "Admin",
    tag_slow: "Demorado",
    tag_caution: "Atenção",
    close_now: "Fechar agora",
    selected: "Selecionado",
    plus_system: " + sistema",
    clean_selected: "Limpar selecionados",
    freed: "Liberado",
    nothing_removed: "nada removido",
    system_items_waiting: "itens do sistema (aguardando permissão)",
    open_programs: "programas abertos",
    permission_denied_measure: "Permissão negada: os itens do sistema não foram medidos.",
    permission_denied_clean: "Permissão negada: os itens do sistema não foram limpos.",
    admin_no_result: "o modo administrador não devolveu resultado",

    history_subtitle: "Limpezas feitas e sessões de Modo Jogo e Modo Economia.",
    history_empty: "Nada por aqui ainda.",

    settings_subtitle: "Aparência e preferências do app.",
    theme_section: "Tema",
    follow_windows: "Seguir o Windows",
    theme_light: "Claro",
    theme_dark: "Escuro",
    language_section: "Idioma",
    selection_remembered: "A limpeza lembra o que você marcou da última vez. Itens de Atenção sempre começam desmarcados.",
    reset_selection: "Voltar à seleção padrão",
    recycle_folders: "Mandar pastas removidas para a Lixeira",
    recycle_folders_hint: "Vale para os grupos Restos e Atenção. O espaço só volta quando a Lixeira for esvaziada.",
    custom_rules_hint: "Categorias suas, no formato do catálogo. Elas passam pelas mesmas regras de segurança e nunca rodam como administrador.",
    open_rules_file: "Abrir arquivo de regras",
    add_game_exe: "+ Adicionar jogo pelo executável",
    pick_game_title: "Escolha o executável do jogo",
    programs_filter: "Programas",
    debloat: "Desbostificar",
    debloat_subtitle: "Tira do Windows o que coleta dados, mostra propaganda e roda à toa. Tudo pode ser desfeito, menos a desinstalação de apps, que voltam pela Microsoft Store.",
    debloat_intro: "Serviços e tarefas de telemetria, anúncios, IA e apps que vieram de brinde. Nada muda antes de você marcar e confirmar. Xbox e Game Bar ficam de fora.",
    checking_windows: "Verificando o Windows…",
    applying_changes: "Aplicando (pode pedir permissão de administrador)…",
    apply_selected: "Aplicar selecionados",
    undo: "Desfazer",
    tag_done: "Feito",
    tag_partly: "Em parte",
    tag_uninstalled: "Desinstalado",
    reinstall_from_store: "Reinstalar pela Store",
    debloat_done: "Pronto. Algumas mudanças só aparecem depois de sair da conta e entrar de novo.",
    permission_denied_debloat: "Permissão negada: os itens que precisam de administrador não foram alterados.",
    minimize: "Minimizar",
    close_window: "Fechar",
    export_report: "Exportar relatório",
    report_title: "Relatório de limpeza",
    save_report_title: "Salvar relatório",
    text_filter: "Texto",
    open_file: "Abrir",

    eco_mode: "Modo Economia",
    eco_mode_subtitle: "Gasta menos energia para a bateria durar mais e devolve tudo ao encerrar.",
    activate_eco: "Ativar Modo Economia",
    deactivate_eco: "Encerrar Modo Economia",
    eco_programs_hint: "A lista é a mesma do Modo Jogo. Para incluir outro programa, adicione por lá.",
    eco_power_efficiency: "Ativar Melhor eficiência de energia",
    eco_energy_saver: "Ligar a Economia de energia na bateria",
    eco_lower_refresh: "Baixar a taxa de atualização da tela",
    eco_end_when_plugged: "Encerrar ao conectar o carregador",
    eco_reopen_on_exit: "Reabrir programas ao encerrar",
    eco_on_battery: "Na bateria. O Modo Economia encerra sozinho quando o carregador for conectado.",
    eco_waiting_unplug: "Carregador conectado. O Modo Economia passa a acompanhar a bateria quando ele for desconectado.",
    eco_manual: "Encerre quando não precisar mais economizar.",
    energy_saver: "Economia de energia",
    saver_on: "ligada",
    saver_only_on_battery: "o Windows só liga na bateria",
    could_not_set_efficiency: "não foi possível ativar Melhor eficiência de energia",
    brightness: "Brilho da tela",
    brightness_hint: "ajuste o brilho em Win+A",
    could_not_change: "não foi possível alterar",
    restored: "voltou ao que era",
    lenovo_select_battery: "para economizar mais, selecione Economia de bateria no Lenovo Vantage",
    step_screen: "Ajustando a tela",

    drivers: "Drivers",
    drivers_subtitle: "Procura drivers mais novos no Windows Update e no fabricante da placa de vídeo. Nada é instalado sem você escolher.",
    drivers_intro: "A busca consulta os servidores da Microsoft e o site do fabricante da placa de vídeo. Pode levar um minuto.",
    check_drivers: "Procurar atualizações",
    check_again: "Procurar de novo",
    checking_graphics: "Verificando a placa de vídeo…",
    checking_windows_update: "Consultando o Windows Update (pode levar um minuto)…",
    installing_drivers: "Instalando (pede permissão de administrador e pode levar alguns minutos)…",
    downloading_installer: "Baixando o instalador do fabricante…",
    graphics_section: "Placa de vídeo",
    windows_update_section: "Windows Update",
    tag_up_to_date: "Em dia",
    download_and_install: "Baixar e instalar",
    open_vendor_page: "Abrir a página do fabricante",
    no_driver_updates: "O Windows Update não tem driver mais novo para este computador.",
    no_graphics_card: "Nenhuma placa de vídeo AMD, NVIDIA ou Intel encontrada.",
    restore_point: "Criar um ponto de restauração antes",
    install_selected: "Instalar selecionados",
    tag_firmware: "Firmware",
    firmware_hint: "Atualização de firmware: mantenha o carregador conectado e não desligue o computador durante a instalação.",
    tag_installed: "Instalado",
    restart_needed: "Reinicie o computador para concluir a instalação.",
    restore_point_failed: "O Windows não criou o ponto de restauração, então nada foi instalado. Ative a Proteção do Sistema ou desmarque a opção.",
    permission_denied_drivers: "Permissão negada: nada foi instalado.",
    installer_started: "O instalador do fabricante foi aberto. Siga os passos dele.",
    installer_not_signed: "O arquivo baixado não tem a assinatura do fabricante e foi apagado.",
    installer_not_started: "Não foi possível abrir o instalador baixado.",
};

pub static EN: Texts = Texts {
    language: Language::En,

    game_mode: "Game Mode",
    cleanup: "Cleanup",
    history: "History",
    settings: "Settings",
    drive_c: "DRIVE C:",
    demo_tag: "Demo",

    game_mode_subtitle: "Closes heavy programs, shuts down WSL and sets the power mode for gaming.",
    preparing_subtitle: "Getting the computer ready.",
    restoring_subtitle: "Restoring the computer.",
    reopening_programs: "Reopening programs…",
    status_section: "Status",
    refresh: "Refresh",
    checking: "Checking…",
    close_programs_section: "Close programs",
    remove: "Remove",
    add_open_program: "+ Add an open program",
    no_other_windows: "No other program has an open window.",
    choose_program: "Choose the program:",
    system_section: "System",
    shutdown_wsl: "Shut down WSL",
    best_performance: "Turn on Best performance",
    reopen_on_exit: "Reopen programs after the game",
    launch_game_section: "Launch game",
    no_game: "None",
    activate: "Turn on Game Mode",
    active_tag: "On",
    no_game_chosen: "No game chosen. End Game Mode when you finish playing.",
    keep_open: "Keep it open",
    what_was_done: "What was done",
    session_resumed: "Session resumed after the app was reopened.",
    deactivate: "End Game Mode",
    finished_subtitle: "Ended. The computer is back to normal.",
    on_exit_section: "On exit",
    nothing_restored: "Nothing needed to be restored.",
    back: "Back",
    step_preparing: "Preparing",
    step_closing: "Closing programs",
    step_wsl: "Shutting down WSL",
    step_power: "Setting the power mode",
    step_game: "Launching the game",

    closed: "closed",
    could_not_close: "could not be closed",
    close_manually: "close it manually",
    still_open: "still open",
    maybe_unsaved: "something may be unsaved; close it manually",
    wsl_running: "running",
    wsl_off: "off",
    wsl_kept_running: "kept running",
    wsl_did_not_stop: "did not shut down",
    wsl_shutdown_hint: "run \"wsl --shutdown\" in a terminal",
    charger: "Charger",
    plugged_in: "plugged in",
    unplugged: "unplugged",
    plug_in: "plug in the charger",
    power_mode: "Power mode",
    limited_by_saver: "limited by Energy saver",
    turn_off_saver: "turn off Energy saver (Win+A)",
    could_not_set_best: "could not turn on Best performance",
    unknown: "unknown",
    could_not_restore: "could not be restored",
    power_settings_hint: "set it in Settings > System > Power & battery",
    lenovo_mode: "Lenovo mode",
    lenovo_adaptive: "Adaptive",
    lenovo_performance: "Performance",
    lenovo_battery_saving: "Battery saving",
    lenovo_check: "check it in Lenovo Vantage",
    lenovo_select_performance: "select Performance in Lenovo Vantage",
    lenovo_back_to_adaptive: "switch back to Adaptive in Lenovo Vantage",
    available_memory: "Available memory",
    low_memory: "low memory; close other programs",
    laptop_screen: "Laptop screen",
    external_monitor: "External monitor",
    primary_screen: "primary",
    second_screen_only: "to play only on it: Win+P > Second screen only",
    open: "open",
    close_if_not_monitoring: "close it if you are not monitoring",
    heavy_programs: "Heavy programs",
    none_open: "none open",
    game: "Game",
    reopened: "reopened",
    not_reopened: "not reopened",
    open_manually: "open it manually",

    cleanup_subtitle: "Analyze what can be removed and check what to clean. Nothing is deleted until you confirm.",
    cleanup_intro: "Temporary files, program caches and installation leftovers.",
    analyze: "Analyze",
    waiting_for_admin: "Waiting for administrator permission…",
    found: "Found",
    analyze_again: "Analyze again",
    measure_system: "Measure system items",
    asks_for_admin: "Asks for administrator permission",
    tag_admin: "Admin",
    tag_slow: "Slow",
    tag_caution: "Caution",
    close_now: "Close now",
    selected: "Selected",
    plus_system: " + system",
    clean_selected: "Clean selected",
    freed: "Freed",
    nothing_removed: "nothing removed",
    system_items_waiting: "system items (waiting for permission)",
    open_programs: "open programs",
    permission_denied_measure: "Permission denied: the system items were not measured.",
    permission_denied_clean: "Permission denied: the system items were not cleaned.",
    admin_no_result: "the administrator mode returned no result",

    history_subtitle: "Cleanups done and Game Mode and Eco Mode sessions.",
    history_empty: "Nothing here yet.",

    settings_subtitle: "Appearance and app preferences.",
    theme_section: "Theme",
    follow_windows: "Follow Windows",
    theme_light: "Light",
    theme_dark: "Dark",
    language_section: "Language",
    selection_remembered: "Cleanup remembers what you checked last time. Caution items always start unchecked.",
    reset_selection: "Back to the default selection",
    recycle_folders: "Send removed folders to the Recycle Bin",
    recycle_folders_hint: "Applies to the Leftovers and Caution groups. The space only comes back when the Recycle Bin is emptied.",
    custom_rules_hint: "Your own categories, in the catalog format. They go through the same safety rules and never run as administrator.",
    open_rules_file: "Open the rules file",
    add_game_exe: "+ Add a game by its executable",
    pick_game_title: "Choose the game executable",
    programs_filter: "Programs",
    debloat: "Decrapify",
    debloat_subtitle: "Removes what collects data, shows ads and runs for nothing. Everything can be undone except app removals, which come back from the Microsoft Store.",
    debloat_intro: "Telemetry services and tasks, ads, AI and bundled apps. Nothing changes until you check and confirm. Xbox and Game Bar are left alone.",
    checking_windows: "Checking Windows…",
    applying_changes: "Applying (it may ask for administrator permission)…",
    apply_selected: "Apply selected",
    undo: "Undo",
    tag_done: "Done",
    tag_partly: "Partly",
    tag_uninstalled: "Uninstalled",
    reinstall_from_store: "Reinstall from the Store",
    debloat_done: "Done. Some changes only show after signing out and back in.",
    permission_denied_debloat: "Permission denied: the items that need administrator rights were not changed.",
    minimize: "Minimize",
    close_window: "Close",
    export_report: "Export report",
    report_title: "Cleanup report",
    save_report_title: "Save report",
    text_filter: "Text",
    open_file: "Open",

    eco_mode: "Eco Mode",
    eco_mode_subtitle: "Spends less power so the battery lasts longer, and puts everything back when it ends.",
    activate_eco: "Turn on Eco Mode",
    deactivate_eco: "End Eco Mode",
    eco_programs_hint: "The list is the same as in Game Mode. To include another program, add it there.",
    eco_power_efficiency: "Turn on Best power efficiency",
    eco_energy_saver: "Turn on Energy saver while on battery",
    eco_lower_refresh: "Lower the screen refresh rate",
    eco_end_when_plugged: "End when the charger is plugged in",
    eco_reopen_on_exit: "Reopen programs when it ends",
    eco_on_battery: "On battery. Eco Mode ends by itself when the charger is plugged in.",
    eco_waiting_unplug: "Charger plugged in. Eco Mode starts following the battery once it is unplugged.",
    eco_manual: "End it when you no longer need to save power.",
    energy_saver: "Energy saver",
    saver_on: "on",
    saver_only_on_battery: "Windows only turns it on while on battery",
    could_not_set_efficiency: "could not turn on Best power efficiency",
    brightness: "Screen brightness",
    brightness_hint: "set the brightness in Win+A",
    could_not_change: "could not be changed",
    restored: "back to what it was",
    lenovo_select_battery: "to save more, select Battery saving in Lenovo Vantage",
    step_screen: "Adjusting the screen",

    drivers: "Drivers",
    drivers_subtitle: "Looks for newer drivers in Windows Update and at the graphics card vendor. Nothing is installed until you choose.",
    drivers_intro: "The search asks Microsoft's servers and the graphics card vendor's site. It can take a minute.",
    check_drivers: "Check for updates",
    check_again: "Check again",
    checking_graphics: "Checking the graphics card…",
    checking_windows_update: "Asking Windows Update (it can take a minute)…",
    installing_drivers: "Installing (it asks for administrator permission and can take a few minutes)…",
    downloading_installer: "Downloading the vendor's installer…",
    graphics_section: "Graphics card",
    windows_update_section: "Windows Update",
    tag_up_to_date: "Up to date",
    download_and_install: "Download and install",
    open_vendor_page: "Open the vendor's page",
    no_driver_updates: "Windows Update has no newer driver for this computer.",
    no_graphics_card: "No AMD, NVIDIA or Intel graphics card found.",
    restore_point: "Create a restore point first",
    install_selected: "Install selected",
    tag_firmware: "Firmware",
    firmware_hint: "Firmware update: keep the charger plugged in and do not turn the computer off while it installs.",
    tag_installed: "Installed",
    restart_needed: "Restart the computer to finish the installation.",
    restore_point_failed: "Windows could not create the restore point, so nothing was installed. Turn on System Protection or uncheck the option.",
    permission_denied_drivers: "Permission denied: nothing was installed.",
    installer_started: "The vendor's installer was opened. Follow its steps.",
    installer_not_signed: "The downloaded file does not carry the vendor's signature and was deleted.",
    installer_not_started: "The downloaded installer could not be opened.",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes_per_language() {
        assert_eq!(PT_BR.size(0), "0 B");
        assert_eq!(PT_BR.size(1536), "2 KB");
        assert_eq!(PT_BR.size(820 * 1024 * 1024), "820 MB");
        assert_eq!(PT_BR.size(6_871_947_674), "6,4 GB");
        assert_eq!(EN.size(6_871_947_674), "6.4 GB");
    }

    #[test]
    fn formats_dates_per_language() {
        let stamp = Stamp { year: 2026, month: 11, day: 4, hour: 9, minute: 5 };
        assert_eq!(PT_BR.date(&stamp), "04/11/2026 09:05");
        assert_eq!(EN.date(&stamp), "2026-11-04 09:05");
    }

    #[test]
    fn reads_old_history_entries() {
        let old = r#"[{"date":"04/11/2026 16:00","kind":"Cleanup","freed":1024,"summary":"3 categorias"}]"#;
        let entries: Vec<crate::storage::HistoryEntry> = serde_json::from_str(old).unwrap();
        assert_eq!(EN.history_date(&entries[0].date), "04/11/2026 16:00");
        assert_eq!(EN.history_summary(&entries[0].summary), "3 categorias");
    }

    #[test]
    fn reads_structured_history_entries() {
        let new = r#"[{"date":{"year":2026,"month":11,"day":4,"hour":16,"minute":0},"kind":"GameMode","freed":0,"summary":{"game":"Hades","seconds":3725}}]"#;
        let entries: Vec<crate::storage::HistoryEntry> = serde_json::from_str(new).unwrap();
        assert_eq!(EN.history_date(&entries[0].date), "2026-11-04 16:00");
        assert_eq!(EN.history_summary(&entries[0].summary), "Hades for 01:02:05");
        assert_eq!(PT_BR.history_summary(&entries[0].summary), "Hades por 01:02:05");
    }
}
