#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod settings_window;

use std::env;
use std::process::ExitCode;

use swatter::agent::{self, BACKGROUND_ARGUMENT, Request, SETTINGS_ARGUMENT};
use swatter::autostart::{self, DISABLE_ARGUMENT, ENABLE_ARGUMENT};
use swatter::settings::Settings;

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let is_done = match arguments[..] {
        [SETTINGS_ARGUMENT] => settings_window::show().is_ok(),
        [ENABLE_ARGUMENT] => autostart::enable_for_session().is_ok(),
        [ENABLE_ARGUMENT, user] => autostart::enable(user).is_ok(),
        [DISABLE_ARGUMENT] => autostart::disable().is_ok(),
        [BACKGROUND_ARGUMENT] => agent::stop_running() && agent::run(false).is_ok(),
        _ => agent::send(Request::OpenSettings) || agent::run(!Settings::file().exists()).is_ok(),
    };
    if is_done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
