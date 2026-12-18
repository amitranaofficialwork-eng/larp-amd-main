use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use super::Name;

const WINDOW_FRAMES: u64 = 2;

fn enabled_from_env() -> bool {
    static ENABLE: OnceLock<bool> = OnceLock::new();
    *ENABLE.get_or_init(|| std::env::var("LARP_MIP_REUSE").as_deref() == Ok("1"))
}

#[derive(Default)]
pub(super) struct Reuse {
    names: HashMap<Name, u64>,
    by_expiry: BTreeMap<u64, Vec<Name>>,
}

impl Reuse {
    pub(super) fn enabled(&self) -> bool {
        enabled_from_env()
    }

    pub(super) fn note_kept(&mut self, frame: u64, name: Name) {
        if !self.enabled() {
            return;
        }
        self.gc(frame);
        let expiry = frame.saturating_add(WINDOW_FRAMES);
        self.names.insert(name, expiry);
        self.by_expiry.entry(expiry).or_default().push(name);
    }

    pub(super) fn protects(&self, frame: u64, name: Name) -> bool {
        self.enabled() && self.names.get(&name).is_some_and(|&expiry| frame < expiry)
    }

    pub(super) fn forget(&mut self, name: Name) {
        self.names.remove(&name);
    }

    pub(super) fn gc(&mut self, frame: u64) {
        while let Some((&expiry, _)) = self.by_expiry.first_key_value() {
            if expiry > frame {
                break;
            }
            if let Some(names) = self.by_expiry.remove(&expiry) {
                for name in names {
                    if self.names.get(&name).copied() == Some(expiry) {
                        self.names.remove(&name);
                    }
                }
            }
        }
    }
}
