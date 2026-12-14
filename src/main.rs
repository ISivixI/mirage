//! Mirage — a macOS-style desktop shell for Windows 11.
//!
//! Replaces the taskbar with a magnifying dock, adds a top menu bar and a
//! Launchpad with every installed app. Run with `--restore-taskbar` to undo
//! the taskbar changes if Mirage was ever force-killed.

#![windows_subsystem = "windows"]

mod app;
mod clock;
mod config;
mod control;
mod design;
mod discover;
mod dock;
mod iconlib;
mod launchpad;
mod online;
mod platform;
mod services;
mod settings;
mod setup;
mod theme;
mod themes;

use std::sync::atomic::{AtomicU8, Ordering};

use config::{Config, TaskbarMode};
use platform::sys;

/// Original taskbar auto-hide state for the panic hook: 0 = unknown, 1 = off, 2 = on.
static ORIGINAL_AUTOHIDE: AtomicU8 = AtomicU8::new(0);

/// Puts the Windows taskbar back the way Mirage found it.
pub fn restore_taskbar(cfg: &mut Config) {
    sys::appbar_release_all();
    if let Some(orig) = cfg.original_taskbar_autohide.take() {
        sys::set_taskbar_autohide(orig);
    }
    sys::set_taskbar_visible(true);
    sys::reset_work_area();
}

/// Applies the chosen taskbar mode, remembering the original state first.
pub fn apply_taskbar_mode(cfg: &mut Config, mode: TaskbarMode) {
    if cfg.original_taskbar_autohide.is_none() {
        let orig = sys::taskbar_autohide();
        cfg.original_taskbar_autohide = Some(orig);
        ORIGINAL_AUTOHIDE.store(if orig { 2 } else { 1 }, Ordering::SeqCst);
        cfg.save(); // persisted before touching anything, so a crash can be undone
    }
    let orig = cfg.original_taskbar_autohide.unwrap_or(false);
    match mode {
        TaskbarMode::Hide => {
            sys::set_taskbar_autohide(true);
            sys::set_taskbar_visible(false);
        }
        TaskbarMode::AutoHide => {
            sys::set_taskbar_autohide(true);
            sys::set_taskbar_visible(true);
        }
        TaskbarMode::Keep => {
            sys::set_taskbar_autohide(orig);
            sys::set_taskbar_visible(true);
            sys::reset_work_area();
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut cfg = Config::load();

    if args.iter().any(|a| a == "--restore-taskbar") {
        restore_taskbar(&mut cfg);
        cfg.save();
        return;
    }

    if !sys::acquire_single_instance() {
        sys::message("Mirage", "Mirage is already running.");
        return;
    }

    // A leftover original state means the last run didn't exit cleanly: undo it first.
    if cfg.original_taskbar_autohide.is_some() {
        restore_taskbar(&mut cfg);
        cfg.save();
    }

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        match ORIGINAL_AUTOHIDE.load(Ordering::SeqCst) {
            1 => sys::set_taskbar_autohide(false),
            2 => sys::set_taskbar_autohide(true),
            _ => {}
        }
        sys::set_taskbar_visible(true);
        sys::reset_work_area();
        default_hook(info);
    }));

    let ppp = sys::primary_monitor().scale * cfg.appearance.ui_scale;
    let dock_rect = {
        // Rough initial placement; the exact physical rect is applied once the window exists.
        let m = sys::primary_monitor();
        [m.x, m.y + 1, m.w, m.h - 1]
    };

    let options = eframe::NativeOptions {
        viewport: app::overlay_builder(app::DOCK_TITLE, dock_rect, ppp)
            .with_drag_and_drop(true)
            .with_icon(app::app_icon()),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    // Each window waiting for vsync in turn made frames take several refresh intervals;
    // DWM already composites without tearing, and Mirage paces its own frames.
    let mut options = options;
    options.glow_options.vsync = false;

    let result = eframe::run_native(
        "Mirage",
        options,
        Box::new(move |cc| Ok(Box::new(app::Mirage::new(cc, cfg)))),
    );
    if let Err(e) = result {
        let mut cfg = Config::load();
        restore_taskbar(&mut cfg);
        cfg.save();
        sys::message(
            "Mirage could not start",
            &format!("{e}\n\nYour taskbar has been restored."),
        );
    }
}
