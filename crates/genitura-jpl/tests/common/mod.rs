//! Общие помощники интеграционных тестов `genitura-jpl`: поиск локальных
//! конвертированных контейнеров и временные каталоги. Данные не коммитятся и
//! не поставляются; отсутствие файла означает пропуск теста.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-jpl-{tag}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp data directory");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn copy_from(&self, source: &Path, name: &str) -> PathBuf {
        let target = self.path.join(name);
        fs::copy(source, &target).expect("copy test container");
        target
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.is_file()).cloned()
}

fn home_cache(relative: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".cache").join(relative))
}

fn manifest_relative(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

pub fn find_de440s() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    for variable in [
        "GENITURA_JPL_TEST_DE440S",
        "GENITURA_JPL_TEST_DE440",
        "GENITURA_JPL_TEST_FILE",
    ] {
        if let Some(value) = std::env::var_os(variable) {
            candidates.push(PathBuf::from(value));
        }
    }
    if let Some(dir) = std::env::var_os("GENITURA_JPL_TEST_DATA_DIR") {
        let dir = PathBuf::from(dir);
        for name in ["de440s.octant", "jpl_de.octant", "de440.octant"] {
            candidates.push(dir.join(name));
        }
    }
    if let Some(dir) = std::env::var_os("GENITURA_TEST_DATA_DIR") {
        let dir = PathBuf::from(dir);
        for name in ["de440s.octant", "jpl_de.octant", "de440.octant"] {
            candidates.push(dir.join(name));
        }
    }
    for name in ["de440s.octant", "de440.octant", "jpl_de.octant"] {
        candidates.push(manifest_relative("local-data/octant").join(name));
    }
    for relative in [
        "optb-data/conv/de440s.octant",
        "jpl-converted-v5/de440s.octant",
        "jpl-converted/de440s.octant",
    ] {
        if let Some(path) = home_cache(relative) {
            candidates.push(path);
        }
    }
    candidates.push(PathBuf::from("/tmp/opencode/jpl-out/de440s.octant"));
    candidates.push(PathBuf::from("/tmp/opencode/de440s.octant"));
    existing(&candidates)
}

pub fn find_inpop21a() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(value) = std::env::var_os("GENITURA_JPL_TEST_INPOP21A") {
        candidates.push(PathBuf::from(value));
    }
    candidates.push(PathBuf::from("/tmp/opencode/inpop21a.octant"));
    for relative in [
        "inpop21a-converted/inpop21a.octant",
        "inpop21a-converted/inpop21a_m100_p100.octant",
        "optb-data/conv/inpop21a_m100_p100.octant",
    ] {
        if let Some(path) = home_cache(relative) {
            candidates.push(path);
        }
    }
    existing(&candidates)
}

pub fn find_epm2021() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(value) = std::env::var_os("GENITURA_JPL_TEST_EPM2021") {
        candidates.push(PathBuf::from(value));
    }
    candidates.push(PathBuf::from("/tmp/opencode/epm2021.octant"));
    for relative in [
        "optb-data/conv/epm2021.octant",
        "epm-converted/epm2021.octant",
    ] {
        if let Some(path) = home_cache(relative) {
            candidates.push(path);
        }
    }
    existing(&candidates)
}

/// Тяжёлый 11-ГиБ EPM2021H проверяется только при явном env-гейте
/// `GENITURA_JPL_TEST_EPM2021H` (путь к `epm2021h.octant`), чтобы обычный
/// `cargo test` не хешировал 11 ГиБ.
pub fn find_epm2021h() -> Option<PathBuf> {
    let value = std::env::var_os("GENITURA_JPL_TEST_EPM2021H")?;
    let path = PathBuf::from(value);
    path.is_file().then_some(path)
}

pub fn find_astro_data_dir() -> Option<PathBuf> {
    for variable in ["GENITURA_TEST_DATA_DIR", "GENITURA_JPL_TEST_DATA_DIR"] {
        if let Some(value) = std::env::var_os(variable) {
            let dir = PathBuf::from(value);
            if dir.join("vsop87e.octant").is_file() {
                return Some(dir);
            }
        }
    }
    let local = manifest_relative("local-data/octant");
    if local.join("vsop87e.octant").is_file() {
        return Some(local);
    }
    None
}
