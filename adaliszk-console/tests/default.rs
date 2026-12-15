// SPDX-FileCopyrightText: 2026, Ádám "AdaLiszk" Liszkai
// SPDX-License-Identifier: MIT

use adaliszk_anymap::Resolvable;
use adaliszk_console::{console_args, console_command, resolve_console, CommandResult};
use serde::Deserialize;
use std::sync::Mutex;

#[derive(Deserialize, Resolvable, Clone)]
struct AppConfig; // <- Normally implemented in the project's API/Prelude/Foundation

#[console_args]
struct StatusArgs
{
    #[arg(long)]
    verbose: bool,
}

/// Captures the flag the default command received.
static SEEN: Mutex<Option<bool>> = Mutex::new(None);

/// Shows the application's status; runs when no subcommand is given
#[console_command(default = true, args = StatusArgs)]
async fn status(_config: &AppConfig, args: &StatusArgs) -> CommandResult
{
    *SEEN.lock().unwrap() = Some(args.verbose);
    Ok(())
}

#[tokio::test]
async fn no_subcommand_falls_back_to_the_default_command()
{
    let mut app = resolve_console("app", ["app"]).expect("the default command resolves");

    app.container.bind(AppConfig);
    app.resolve().await.expect("dispatch succeeds");

    assert_eq!(SEEN.lock().unwrap().take(), Some(false));
}

#[tokio::test]
async fn the_default_commands_flags_work_without_naming_it()
{
    let mut app =
        resolve_console("app", ["app", "--verbose"]).expect("the default command resolves");

    app.container.bind(AppConfig);
    app.resolve().await.expect("dispatch succeeds");

    assert_eq!(SEEN.lock().unwrap().take(), Some(true));
}

#[tokio::test]
async fn the_default_command_still_resolves_when_named_explicitly()
{
    let mut app =
        resolve_console("app", ["app", "status", "--verbose"]).expect("the command resolves");

    app.container.bind(AppConfig);
    app.resolve().await.expect("dispatch succeeds");

    assert_eq!(SEEN.lock().unwrap().take(), Some(true));
}
