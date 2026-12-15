// SPDX-FileCopyrightText: 2026, Ádám "AdaLiszk" Liszkai
// SPDX-License-Identifier: MIT

use proc_macro::TokenStream;

mod command;

///
/// # Register a command from a free `async fn`
///
/// Each parameter is resolved from the `adaliszk_commands::Container` by its type, so every
/// parameter type must implement `Resolvable` and be bound in the container before the command
/// runs. The command name is the function name, or `#[command(name = "...")]`. Its one-line
/// description comes from the first `///` line, or `#[command(about = "...")]`. An optional
/// `tag = "..."` makes the command opt-in: it resolves only when the application enables the
/// tag, e.g. with `resolve_commands_with_tags`. An optional `default = true` marks it the
/// fallback command, run when no other command name is given.
///
/// ```rust
/// use adaliszk_anymap::Resolvable;
/// use adaliszk_commands::{command, CommandResult};
///
/// #[derive(Resolvable, Clone)]
/// struct AppConfig { verbose: bool }
///
/// /// Does the example thing
/// #[command] // registers as `example`
/// async fn example(_config: &AppConfig) -> CommandResult
/// {
///     Ok(())
/// }
/// ```
///
/// There is no clap involvement here; parsing arguments and binding them into the container is
/// the clap front-end's responsibility.
///
#[proc_macro_attribute]
pub fn command(attr: TokenStream, item: TokenStream) -> TokenStream
{
    command::expand(attr, item)
}
