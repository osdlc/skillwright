//! `skillwright model` — one marketplace, loaded and resolved, printed as
//! JSON for other tools to read.
//!
//! The document is the core's ([`tradecraft_core::model::document`]), the
//! same one the wasm package returns. This file finds the vault, prints the
//! document and turns a refusal into an exit code.

use tradecraft_core::NativeVfs;
use tradecraft_core::model::marketplace_model;

use crate::ctx::CommandContext;
use crate::exit::{EXIT_OK, failed};
use crate::report::{print_json, render_warning_line};
use crate::resolve::{RunFlags, resolve_run};

/// Print the model of the vault's marketplace, or of the one `--marketplace`
/// names. Writes no file, and reads nothing under `dist/`.
pub fn run_model(flags: &RunFlags, ctx: &mut CommandContext<'_>) -> i32 {
    let loaded = match resolve_run(flags, &ctx.cwd, ctx.err) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    let model = match marketplace_model(&NativeVfs, &loaded, &flags.harnesses) {
        Ok(model) => model,
        Err(err) => return failed(ctx.err, "model", &err.reason()),
    };
    if let Err(code) = print_json(ctx, &model) {
        return code;
    }
    for warning in &model.warnings {
        let _ = writeln!(ctx.err, "{}", render_warning_line(warning));
    }
    EXIT_OK
}
