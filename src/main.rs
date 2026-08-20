use std::collections::BTreeMap;

use zellij_tile::prelude::*;

/// Minimal session-jump plugin for zellij 0.43.1.
///
/// Loaded through an alias whose KDL block carries either a fixed target or a
/// 1-based position into the session list:
///
/// ```kdl
/// plugins {
///     sw-01 location="file:/home/jiangy/.config/zellij/plugins/session-switch.wasm" {
///         position 1
///     }
/// }
/// ```
///
/// `position N` switches to the Nth session of the `SessionUpdate` list, which
/// zellij assembles from a name-keyed BTreeMap — i.e. alphabetical order.
/// `target "name"` (still supported) switches to that session, creating it if
/// missing; a position beyond the list length just closes the pane (no-op).
///
/// `SwitchSession` requires the `ChangeApplicationState` permission, checked
/// against the plugin's in-memory grant; `request_permission` on load applies a
/// cached grant immediately (otherwise zellij prompts once). `ReadApplicationState`
/// is needed for event delivery. The switch fires as soon as both the session
/// list (for positions) and the grant have arrived.
#[derive(Default)]
struct SessionSwitch {
    target: Option<String>,
    position: Option<usize>,
    sessions: Option<Vec<String>>,
    switched: bool,
}

impl SessionSwitch {
    fn try_switch(&mut self) {
        if self.switched {
            return;
        }
        let destination = self.target.clone().or_else(|| {
            let sessions = self.sessions.as_ref()?;
            self.position.and_then(|p| {
                if p == 0 || p > sessions.len() {
                    // list known but position out of range: no-op press
                    Some(String::new())
                } else {
                    sessions.get(p - 1).cloned()
                }
            })
        });
        if let Some(name) = destination {
            if name.is_empty() {
                close_self();
            } else {
                switch_session(Some(&name));
                close_self();
            }
            self.switched = true;
        }
    }
}

impl ZellijPlugin for SessionSwitch {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        self.target = configuration.get("target").cloned();
        self.position = configuration.get("position").and_then(|p| p.parse().ok());
        if self.target.is_some() || self.position.is_some() {
            request_permission(&[
                PermissionType::ChangeApplicationState,
                PermissionType::ReadApplicationState,
            ]);
        }
        subscribe(&[EventType::SessionUpdate, EventType::PermissionRequestResult]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(PermissionStatus::Granted) => self.try_switch(),
            Event::SessionUpdate(session_infos, _) => {
                self.sessions = Some(session_infos.iter().map(|s| s.name.clone()).collect());
                self.try_switch();
            }
            _ => (),
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}

register_plugin!(SessionSwitch);
