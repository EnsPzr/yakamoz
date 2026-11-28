//! A background thread that owns every display handle.
//!
//! DDC/CI calls are slow (tens of milliseconds each, more with retries), so they never run on
//! the UI thread. The UI sends [`Command`]s and gets a fresh [`Snapshot`] back after each one.

use std::{
    collections::HashMap,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use crate::backend::{self, Label};

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Re-scan displays, unless a scan happened very recently (sent when the panel opens).
    Refresh,
    /// Re-scan displays now (sent when a monitor is plugged in or removed, or on request).
    Rescan,
    Set {
        id: String,
        percent: u8,
    },
    SetAll {
        percent: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayState {
    /// Stable while the display stays connected; see [`backend::Display::id`].
    pub id: String,
    pub label: Label,
    /// `None` if the last read failed.
    pub brightness: Option<u8>,
}

pub type Snapshot = Vec<DisplayState>;

/// Rapid duplicate refreshes (e.g. opening the panel repeatedly) are coalesced.
const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(2);

pub fn spawn(on_update: impl Fn(Snapshot) + Send + 'static) -> Sender<Command> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("yakamoz-displays".into())
        .spawn(move || run(rx, on_update))
        .expect("failed to spawn display worker");
    tx
}

struct Entry {
    display: Box<dyn backend::Display>,
    state: DisplayState,
}

fn run(rx: Receiver<Command>, on_update: impl Fn(Snapshot)) {
    let mut entries = load();
    let mut last_scan = Instant::now();
    on_update(snapshot(&entries));

    while let Ok(first) = rx.recv() {
        // Drain the queue so a burst of slider moves only touches the hardware once per display.
        let mut cmds = vec![first];
        cmds.extend(rx.try_iter());

        for cmd in coalesce(cmds) {
            match cmd {
                Command::Refresh if last_scan.elapsed() < MIN_REFRESH_INTERVAL => {}
                Command::Refresh | Command::Rescan => {
                    entries = load();
                    last_scan = Instant::now();
                }
                Command::Set { id, percent } => {
                    if let Some(e) = entries.iter_mut().find(|e| e.state.id == id) {
                        apply(e, percent);
                    }
                }
                Command::SetAll { percent } => entries.iter_mut().for_each(|e| apply(e, percent)),
            }
        }
        on_update(snapshot(&entries));
    }
}

fn load() -> Vec<Entry> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    backend::enumerate()
        .into_iter()
        .map(|mut display| {
            let brightness = display
                .get()
                .inspect_err(|e| log::warn!("reading {:?}: {e:#}", display.label()))
                .ok();
            let label = display.label();
            let id = unique(&mut seen, display.id());
            Entry {
                display,
                state: DisplayState {
                    id,
                    label,
                    brightness,
                },
            }
        })
        .collect()
}

/// Backends should hand out unique ids, but never let two displays share one.
fn unique(seen: &mut HashMap<String, usize>, id: String) -> String {
    let n = seen.entry(id.clone()).or_insert(0);
    *n += 1;
    if *n == 1 { id } else { format!("{id}#{n}") }
}

fn apply(e: &mut Entry, percent: u8) {
    let percent = percent.min(100);
    match e.display.set(percent) {
        // Reading back immediately is unreliable on many monitors, so trust the write.
        Ok(()) => e.state.brightness = Some(percent),
        Err(err) => log::warn!("setting {:?} to {percent}%: {err:#}", e.state.label),
    }
}

fn snapshot(entries: &[Entry]) -> Snapshot {
    entries.iter().map(|e| e.state.clone()).collect()
}

/// Dragging a slider produces a stream of `Set`s faster than DDC/CI can apply them. Inside a
/// burst, keep only the last `Set` per display (and the last `SetAll`), and a single scan,
/// preserving the relative order of what remains.
fn coalesce(cmds: Vec<Command>) -> Vec<Command> {
    let mut out: Vec<Command> = Vec::with_capacity(cmds.len());
    for cmd in cmds {
        match &cmd {
            Command::Set { id, .. } => {
                let id = id.clone();
                out.retain(|c| !matches!(c, Command::Set { id: other, .. } if *other == id));
            }
            Command::SetAll { .. } => out.retain(|c| !matches!(c, Command::SetAll { .. })),
            // A forced rescan supersedes a pending (rate-limited) refresh, not the reverse.
            Command::Rescan => {
                out.retain(|c| !matches!(c, Command::Refresh | Command::Rescan));
            }
            Command::Refresh => {
                if out
                    .iter()
                    .any(|c| matches!(c, Command::Refresh | Command::Rescan))
                {
                    continue;
                }
            }
        }
        out.push(cmd);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(id: &str, percent: u8) -> Command {
        Command::Set {
            id: id.into(),
            percent,
        }
    }

    #[test]
    fn coalesce_keeps_last_set_per_display() {
        let out = coalesce(vec![
            set("a", 10),
            set("b", 20),
            set("a", 30),
            Command::SetAll { percent: 40 },
            set("b", 50),
        ]);
        assert_eq!(
            out,
            vec![set("a", 30), Command::SetAll { percent: 40 }, set("b", 50)]
        );
    }

    #[test]
    fn coalesce_scans_once_and_prefers_forced() {
        let out = coalesce(vec![Command::Refresh, Command::Rescan, Command::Refresh]);
        assert_eq!(out, vec![Command::Rescan]);
    }

    #[test]
    fn ids_are_made_unique() {
        let mut seen = HashMap::new();
        assert_eq!(unique(&mut seen, "x".into()), "x");
        assert_eq!(unique(&mut seen, "x".into()), "x#2");
        assert_eq!(unique(&mut seen, "y".into()), "y");
    }
}
