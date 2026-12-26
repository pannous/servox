/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! The favorites bar: a star next to the location, and a panel listing the starred URLs.

use std::path::PathBuf;
use std::{env, fs, io};

use egui::{Panel, Role, Ui, WidgetInfo};
use log::error;

use crate::desktop::gui::{Gui, truncate_with_ellipsis};
use crate::running_app_state::UserInterfaceCommand;
use crate::window::ServoShellWindow;

/// File in the home directory with one URL per line.
const FAVORITES_FILE: &str = ".servo-favorites.txt";
const MAX_LABEL_LENGTH: usize = 30;

pub(crate) struct Favorites {
    urls: Vec<String>,
    panel_visible: bool,
}

fn favorites_path() -> PathBuf {
    env::home_dir().unwrap_or_default().join(FAVORITES_FILE)
}

fn star_toggle(ui: &mut Ui, selected: bool, label: &str) -> bool {
    let button = ui.add(Gui::toolbar_button(if selected { "★" } else { "☆" }));
    button.widget_info(|| {
        let mut info = WidgetInfo::new(Role::Button);
        info.label = Some(label.into());
        info.selected = Some(selected);
        info
    });
    button.clicked()
}

impl Favorites {
    pub(crate) fn load() -> Self {
        let path = favorites_path();
        let content = fs::read_to_string(&path).unwrap_or_else(|error| {
            if error.kind() != io::ErrorKind::NotFound {
                error!("Cannot read favorites from {}: {error}", path.display());
            }
            String::new()
        });
        let urls = content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        Self {
            urls,
            panel_visible: false,
        }
    }

    fn toggle(&mut self, url: &str) {
        match self.urls.iter().position(|favorite| favorite == url) {
            Some(index) => {
                self.urls.remove(index);
            },
            None => self.urls.push(url.to_owned()),
        }
        let path = favorites_path();
        if let Err(error) = fs::write(&path, self.urls.join("\n")) {
            error!("Cannot save favorites to {}: {error}", path.display());
        }
    }

    /// The star that adds the current location to the favorites or removes it.
    pub(crate) fn location_star(&mut self, ui: &mut Ui, location: &str) {
        let is_favorite = self.urls.iter().any(|favorite| favorite == location);
        if star_toggle(ui, is_favorite, "Favorite") {
            self.toggle(location);
        }
    }

    /// The button that shows or hides the panel.
    pub(crate) fn panel_toggle(&mut self, ui: &mut Ui) {
        if !self.urls.is_empty() && star_toggle(ui, self.panel_visible, "Toggle favorites panel") {
            self.panel_visible = !self.panel_visible;
        }
    }

    /// Shows the panel if it is enabled, and returns its bottom edge.
    pub(crate) fn panel(&self, ctx: &mut Ui, window: &ServoShellWindow) -> Option<f32> {
        if !self.panel_visible || self.urls.is_empty() {
            return None;
        }
        let panel = Panel::top("favorites").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Favorites:");
                ui.separator();
                for url in &self.urls {
                    let button = ui.button(truncate_with_ellipsis(url, MAX_LABEL_LENGTH));
                    button.widget_info(|| {
                        let mut info = WidgetInfo::new(Role::Button);
                        info.label = Some(format!("Go to {url}"));
                        info
                    });
                    if button.clicked() {
                        window.queue_user_interface_command(UserInterfaceCommand::Go(url.clone()));
                    }
                }
            });
        });
        Some(panel.response.rect.max.y)
    }
}
