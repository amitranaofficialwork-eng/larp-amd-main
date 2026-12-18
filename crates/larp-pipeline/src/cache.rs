use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};

use anyhow::{Context, Result};

use crate::Converter;

/// Identifies one conversion result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey(blake3::Hash);

impl CacheKey {
    pub fn new(converter: &dyn Converter, input: &[u8]) -> Self {
        let mut h = blake3::Hasher::new();
        h.update(converter.id().as_bytes());
        h.update(&[0]);
        h.update(&converter.version().to_le_bytes());
        h.update(input);
        CacheKey(h.finalize())
    }

    pub fn to_hex(&self) -> String {
        self.0.to_hex().to_string()
    }

    fn bytes(&self) -> [u8; 32] {
        *self.0.as_bytes()
    }
}

/// Content-addressed store under the user's cache directory.
#[derive(Debug)]
pub struct Cache {
    root: PathBuf,
    packed: Option<PackedStore>,
}

impl Cache {
    /// Opens (creating) a cache at `root`. Refuses locations inside the repo.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        larp_core::ensure_outside_repo(&root)?;
        std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
        let packed = packed_enabled().then(|| PackedStore::open(root.clone()));
        Ok(Cache { root, packed })
    }

    pub fn path_for(&self, key: &CacheKey) -> PathBuf {
        let hex = key.to_hex();
        self.root.join(&hex[..2]).join(&hex[2..])
    }

    /// Returns the cached output for `input`, converting it first if needed.
    pub fn get_or_convert(&self, converter: &dyn Converter, input: &[u8]) -> Result<PathBuf> {
        let looking = larp_tracy::zone!("cache: look up");
        let key = CacheKey::new(converter, input);
        let path = self.path_for(&key);
        let found = path.is_file();
        drop(looking);
        if found {
            tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache: hit");
            return Ok(path);
        }
        let output = converter
            .convert(input)
            .with_context(|| format!("converter {} v{}", converter.id(), converter.version()))?;
        let _zone = larp_tracy::zone!("cache: write");
        let dir = path.parent().expect("hashed path has a parent");
        std::fs::create_dir_all(dir)?;
        // Write-then-rename so readers never see partial output.
        let tmp = tempfile_in(dir);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let written = file.write_all(&output);
        drop(file);
        let published = written.and_then(|()| std::fs::rename(&tmp, &path));
        if published.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        published?;
        Ok(path)
    }

    /// Returns cached bytes for `input`, converting and caching if missing.
    /// Uses `shaders.data` / `shaders.index` when packed cache is enabled.
    pub fn get_or_convert_bytes(&self, converter: &dyn Converter, input: &[u8]) -> Result<Vec<u8>> {
        let key = CacheKey::new(converter, input);
        if let Some(packed) = &self.packed {
            if let Some(bytes) = packed.read(&key) {
                tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache: packed hit");
                return Ok(bytes);
            }
            let output = converter
                .convert(input)
                .with_context(|| format!("converter {} v{}", converter.id(), converter.version()))?;
            if let Err(error) = packed.write(&key, &output) {
                tracing::debug!(%error, converter = converter.id(), key = %key.to_hex(), "cache: packed write failed");
            }
            return Ok(output);
        }
        let path = self.get_or_convert(converter, input)?;
        std::fs::read(&path).with_context(|| format!("reading {}", path.display()))
    }

    /// Removes one cached entry (packed and loose).
    pub fn remove(&self, converter: &dyn Converter, input: &[u8]) {
        let key = CacheKey::new(converter, input);
        if let Some(packed) = &self.packed {
            packed.remove(&key);
        }
        let _ = std::fs::remove_file(self.path_for(&key));
    }
}

fn tempfile_in(dir: &Path) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".tmp-{}-{n}", std::process::id()))
}

fn packed_enabled() -> bool {
    std::env::var("LARP_SHADER_PACKFILE")
        .map(|v| !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
        .unwrap_or(true)
}

const SHADERS_DATA: &str = "shaders.data";
const SHADERS_INDEX: &str = "shaders.index";
const INDEX_TAG: &[u8; 8] = b"VICSIDX1";
const INDEX_RECORD: usize = 32 + 8 + 4 + 16;

#[derive(Debug, Clone, Copy)]
struct PackedEntry {
    offset: u64,
    len: u32,
    hash16: [u8; 16],
}

#[derive(Debug)]
struct PackedStore {
    data: PathBuf,
    index: PathBuf,
    entries: RwLock<HashMap<[u8; 32], PackedEntry>>,
    writer: Mutex<()>,
}

impl PackedStore {
    fn open(root: PathBuf) -> Self {
        let data = root.join(SHADERS_DATA);
        let index = root.join(SHADERS_INDEX);
        let entries = Self::load_index(&index).unwrap_or_default();
        Self {
            data,
            index,
            entries: RwLock::new(entries),
            writer: Mutex::new(()),
        }
    }

    fn load_index(path: &Path) -> Option<HashMap<[u8; 32], PackedEntry>> {
        let bytes = std::fs::read(path).ok()?;
        if bytes.len() < INDEX_TAG.len() || &bytes[..INDEX_TAG.len()] != INDEX_TAG {
            return None;
        }
        let mut map = HashMap::new();
        let body = &bytes[INDEX_TAG.len()..];
        let records = body.len() / INDEX_RECORD;
        for i in 0..records {
            let at = i * INDEX_RECORD;
            let rec = &body[at..at + INDEX_RECORD];
            let mut key = [0u8; 32];
            key.copy_from_slice(&rec[..32]);
            let mut hash16 = [0u8; 16];
            hash16.copy_from_slice(&rec[44..60]);
            let entry = PackedEntry {
                offset: u64::from_le_bytes(rec[32..40].try_into().ok()?),
                len: u32::from_le_bytes(rec[40..44].try_into().ok()?),
                hash16,
            };
            map.insert(key, entry);
        }
        Some(map)
    }

    fn read(&self, key: &CacheKey) -> Option<Vec<u8>> {
        let k = key.bytes();
        let entry = self
            .entries
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(&k)
            .copied()?;
        let mut file = std::fs::File::open(&self.data).ok()?;
        if file.seek(SeekFrom::Start(entry.offset)).ok()? != entry.offset {
            return None;
        }
        let mut out = vec![0u8; entry.len as usize];
        file.read_exact(&mut out).ok()?;
        let hash = blake3::hash(&out);
        (hash.as_bytes()[..16] == entry.hash16).then_some(out)
    }

    fn write(&self, key: &CacheKey, bytes: &[u8]) -> Result<()> {
        let _held = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::create_dir_all(
            self.data
                .parent()
                .expect("packed cache files are under the cache root"),
        )?;
        let mut data = std::fs::OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&self.data)?;
        let offset = data.seek(SeekFrom::End(0))?;
        data.write_all(bytes)?;
        drop(data);

        let hash = blake3::hash(bytes);
        let mut index = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.index)?;
        if index.metadata()?.len() == 0 {
            index.write_all(INDEX_TAG)?;
        }
        let mut rec = [0u8; INDEX_RECORD];
        rec[..32].copy_from_slice(&key.bytes());
        rec[32..40].copy_from_slice(&offset.to_le_bytes());
        rec[40..44].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        rec[44..60].copy_from_slice(&hash.as_bytes()[..16]);
        index.write_all(&rec)?;
        drop(index);

        self.entries
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                key.bytes(),
                PackedEntry {
                    offset,
                    len: bytes.len() as u32,
                    hash16: hash.as_bytes()[..16].try_into().expect("slice length checked"),
                },
            );
        Ok(())
    }

    fn remove(&self, key: &CacheKey) {
        self.entries
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&key.bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Converter for Echo {
        fn id(&self) -> &'static str {
            "test.echo"
        }
        fn version(&self) -> u32 {
            1
        }
        fn convert(&self, input: &[u8]) -> anyhow::Result<Vec<u8>> {
            Ok(input.iter().rev().copied().collect())
        }
    }

    #[test]
    fn packed_cache_roundtrip_and_remove() -> anyhow::Result<()> {
        let root = std::env::temp_dir().join(format!("larp-pipeline-cache-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        // SAFETY: test-scoped process env tweak.
        unsafe {
            std::env::set_var("LARP_SHADER_PACKFILE", "1");
        }
        let cache = Cache::open(root.clone())?;
        let input = b"abcdef";
        let first = cache.get_or_convert_bytes(&Echo, input)?;
        let second = cache.get_or_convert_bytes(&Echo, input)?;
        assert_eq!(first, b"fedcba");
        assert_eq!(second, first);
        assert!(std::fs::metadata(root.join(SHADERS_DATA)).is_ok());
        assert!(std::fs::metadata(root.join(SHADERS_INDEX)).is_ok());
        cache.remove(&Echo, input);
        std::fs::remove_file(root.join(SHADERS_DATA))?;
        std::fs::remove_file(root.join(SHADERS_INDEX))?;
        std::fs::remove_dir(root)?;
        // SAFETY: test-scoped process env cleanup.
        unsafe {
            std::env::remove_var("LARP_SHADER_PACKFILE");
        }
        Ok(())
    }
}
