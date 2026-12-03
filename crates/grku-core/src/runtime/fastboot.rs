//! The fast-boot files of a package (`runtime/fastboot/`).
//!
//! A firmware build with the fast-boot loader has two script commands that
//! read and run code from the card:
//!
//! - `SYS_buildinfo 0` writes the probe words (`FAST_PROBE`) into the first
//!   script array: a magic word, the interface version, the project number of
//!   the camera, and the firmware version.
//! - `SYS_memovr PATH 0 call` reads the start of `PATH` into the first script
//!   array and calls it there.
//!
//! The official firmware has other commands under these names. Its
//! `SYS_buildinfo` ignores the argument, so the probe words stay 0. The loader
//! sends `SYS_memovr` only after the probe found the fast-boot loader.
//!
//! A fast-boot file (`F<project><version>.BIN`, `FastRelease::path`) is the
//! installer of a runtime build, built for the RTOS side of one firmware
//! release. Its head (`runtime/fastboot/head.S`) loads the file to the top
//! of the RTOS code region and runs SCAN. The install file of the release
//! (`I<project><version>.BIN`, `install_file`) is the same head with the
//! install vector, so INSTALL loads the file again and uses no memory that
//! SCAN left. So on a firmware build with the fast-boot loader, GRKU
//! installs before Linux mounts the card, and the package is the same for
//! each build.

use anyhow::{ensure, Context, Result};

use crate::camera::{Camera, CAMERAS};
use crate::card::{PACKAGE_FOLDER, RTOS_PACKAGE_FOLDER};
use crate::Files;

/// The probe words of a firmware build with the fast-boot loader, in the
/// first script array: "SDNC", then the version of the interface.
pub const FAST_PROBE_MAGIC: u32 = 0x434e_4453;
pub const FAST_INTERFACE: u32 = 1;

/// The address of a fast-boot file in the RTOS: its head, then at
/// `FAST_BASE + FAST_HEAD_SIZE` the scan vector, then the install vector
/// (`runtime/fastboot/fast.ld`).
pub const FAST_BASE: u32 = 0x54c0_0000;
/// The bytes of the head, which the loader reads into its first script array.
pub const FAST_HEAD_SIZE: usize = 1024;
/// The most bytes of a fast-boot file: the top of the RTOS code region.
pub const FAST_MAX_SIZE: usize = 0x40_0000;

/// The offset in the head of its entry word: the vector that the head calls
/// after it loaded the file (`runtime/fastboot/fast.ld`).
pub const FAST_ENTRY_OFFSET: usize = FAST_HEAD_SIZE - 4;
/// The offset in the head of its status word. The head runs from the first
/// script array, so the loader reads the word as `ba[FAST_STATUS_INDEX]`.
/// SCAN or INSTALL writes its exit status there. The word keeps
/// `FAST_STATUS_NOT_RUN` when the head does not call the vector, and the
/// loader sets `FAST_STATUS_NOT_READ` before it reads a file into the array.
pub const FAST_STATUS_OFFSET: usize = FAST_HEAD_SIZE - 8;
pub const FAST_STATUS_INDEX: usize = FAST_STATUS_OFFSET / 4;
pub const FAST_STATUS_NOT_RUN: u32 = 998;
pub const FAST_STATUS_NOT_READ: u32 = 999;
/// The vectors of a fast-boot file, after its head: scan, then install.
pub const FAST_SCAN_VECTOR: u32 = FAST_BASE + FAST_HEAD_SIZE as u32;
pub const FAST_INSTALL_VECTOR: u32 = FAST_SCAN_VECTOR + 4;

/// The code sums in the head (`runtime/fastboot/head.S`): one word for each
/// code page, from the scan vector to the end of the code (`_code_end`).
pub const FAST_SUMS_OFFSET: usize = 0x280;
pub const FAST_SUMS_WORDS: usize = 84;
/// The number of code pages: 0 in a fast-boot file, which loads the file.
pub const FAST_PAGES_OFFSET: usize = FAST_SUMS_OFFSET + FAST_SUMS_WORDS * 4;
/// The size of a code page as a shift: 12 is 4 KB.
pub const FAST_SHIFT_OFFSET: usize = FAST_PAGES_OFFSET + 4;
/// The end of the code (`_code_end` of `fast.ld`), which the linker writes.
pub const FAST_CODE_END_OFFSET: usize = FAST_SHIFT_OFFSET + 4;
/// SCAN writes the plan header (`abi::PLAN_FIELDS`) over the code sums of the
/// head, which a fast-boot file does not use: the loader reads it as
/// `ba[FAST_PLAN_INDEX..]`, so no plan file reaches the card.
pub const FAST_PLAN_INDEX: usize = FAST_SUMS_OFFSET / 4;
pub const FAST_PLAN_WORDS: usize = crate::abi::PLAN_HEADER_SIZE / 4;

fn word_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().expect("a word"))
}

/// The sum of the code page `words`, as the head computes it.
fn page_sum(words: &[u8]) -> u32 {
    words.as_chunks::<4>().0.iter().fold(0, |sum, word| {
        u32::from_le_bytes(*word).wrapping_add(sum.rotate_right(27))
    })
}

/// The install file of a fast-boot file: the head of `fast_file`, with the
/// install vector as the entry word. The head loads the whole fast-boot file
/// again, so INSTALL does not depend on memory that SCAN left.
pub fn install_file(fast_file: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        fast_file.len() > FAST_HEAD_SIZE,
        "A fast-boot file is longer than its head"
    );
    let mut head = fast_file[..FAST_HEAD_SIZE].to_vec();
    let entry = &mut head[FAST_ENTRY_OFFSET..];
    ensure!(
        entry == FAST_SCAN_VECTOR.to_le_bytes(),
        "The head of the fast-boot file does not call the scan vector"
    );
    entry.copy_from_slice(&FAST_INSTALL_VECTOR.to_le_bytes());
    Ok(head)
}

/// A firmware release that can have a fast-boot file: a camera and one of
/// its firmware versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastRelease {
    pub camera: &'static Camera,
    pub firmware: &'static str,
}

impl FastRelease {
    /// The release of `camera` with `firmware`.
    pub fn new(camera: &'static Camera, firmware: &str) -> Result<Self> {
        let firmware = camera
            .versions()
            .into_iter()
            .find(|version| *version == firmware)
            .with_context(|| format!("{} has no firmware {firmware}", camera.name))?;
        let release = Self { camera, firmware };
        ensure!(
            release.version().is_some(),
            "The firmware version {firmware} has no fast-boot number"
        );
        Ok(release)
    }

    /// The firmware version as the probe gives it: 2.10 is 210.
    fn version(&self) -> Option<u32> {
        let (major, minor) = self.firmware.split_once('.')?;
        let digits = format!("{major}{minor}");
        (digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse().ok())
            .flatten()
    }

    /// The number of the release in the loader: the project number times
    /// 1000, plus the firmware version.
    pub fn number(&self) -> u32 {
        self.camera.project() * 1000 + self.version().unwrap_or_default()
    }

    /// The name of the fast-boot file, such as `F588210.BIN`.
    pub fn name(&self) -> String {
        format!("F{}.BIN", self.number())
    }

    /// The path of the fast-boot file in a package.
    pub fn path(&self) -> String {
        format!("{PACKAGE_FOLDER}/{}", self.name())
    }

    /// The path of the fast-boot file in the RTOS, which its head reads.
    pub fn rtos_path(&self) -> String {
        format!("{RTOS_PACKAGE_FOLDER}\\{}", self.name())
    }

    /// The name of the install file (`install_file`), such as `I588210.BIN`.
    pub fn install_name(&self) -> String {
        format!("I{}.BIN", self.number())
    }

    /// The path of the install file in a package.
    pub fn install_path(&self) -> String {
        format!("{PACKAGE_FOLDER}/{}", self.install_name())
    }

    /// The path of the install file in the RTOS, which the loader calls.
    pub fn install_rtos_path(&self) -> String {
        format!("{RTOS_PACKAGE_FOLDER}\\{}", self.install_name())
    }

    /// The runtime build of the release: that of the first release of the
    /// camera with the version. A later release with the same version is a
    /// factory build, which no fast-boot firmware has.
    pub fn target(&self) -> &'static str {
        self.camera
            .releases
            .iter()
            .find(|release| release.firmware == self.firmware)
            .map(|release| release.target)
            .expect("a release of the camera")
    }

    /// The release of a fast-boot file at `path` in a package.
    pub fn of_path(path: &str) -> Option<Self> {
        Self::all().find(|release| release.path() == path)
    }

    /// The release of an install file at `path` in a package.
    pub fn of_install_path(path: &str) -> Option<Self> {
        Self::all().find(|release| release.install_path() == path)
    }

    /// Each release that can have a fast-boot file.
    fn all() -> impl Iterator<Item = Self> {
        CAMERAS.into_iter().flat_map(|camera| {
            camera
                .versions()
                .into_iter()
                .filter_map(move |firmware| Self::new(camera, firmware).ok())
        })
    }
}

/// The fast-boot files of `files`, by release, in path order.
pub fn fast_files(files: &Files) -> Vec<(FastRelease, &Vec<u8>)> {
    files
        .iter()
        .filter_map(|(path, bytes)| Some((FastRelease::of_path(path)?, bytes)))
        .collect()
}

/// Checks a fast-boot file of `release`: it has the size of a head and a
/// blob, its head names its own path, calls the scan vector, and has its
/// status word, and it names its runtime build.
pub fn check_fast_file(release: &FastRelease, bytes: &[u8]) -> Result<()> {
    let name = release.name();
    ensure!(
        bytes.len() > FAST_HEAD_SIZE && bytes.len() <= FAST_MAX_SIZE,
        "{name} does not have the size of a fast-boot file"
    );
    let path = release.rtos_path();
    ensure!(
        bytes[..FAST_HEAD_SIZE]
            .windows(path.len())
            .any(|part| part == path.as_bytes()),
        "The head of {name} does not read {path}"
    );
    install_file(bytes).with_context(|| format!("The head of {name}"))?;
    ensure!(
        bytes[FAST_STATUS_OFFSET..FAST_ENTRY_OFFSET] == FAST_STATUS_NOT_RUN.to_le_bytes(),
        "The head of {name} has no status word"
    );
    let marker = format!("{}{}\0", crate::packaging::TARGET_MARKER, release.target());
    ensure!(
        bytes
            .windows(marker.len())
            .any(|part| part == marker.as_bytes()),
        "{name} is not the {} runtime",
        release.target()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{GR3, GR3X, GR4};

    #[test]
    fn fast_releases_have_short_names_and_their_runtime_build() {
        let cases = [
            (&GR3, "2.10", "F588210.BIN", "gr3-2.10"),
            (&GR3, "2.20", "F588220.BIN", "gr3-2.10"),
            (&GR3X, "1.60", "F609160.BIN", "gr3-2.10"),
            (&GR3X, "1.70", "F609170.BIN", "gr3-2.10"),
            (&GR4, "1.11", "F636111.BIN", "gr4-1.11"),
            // Not the factory build of 1.20.
            (&GR4, "1.20", "F636120.BIN", "gr4-1.20"),
        ];
        for (camera, firmware, name, target) in cases {
            let release = FastRelease::new(camera, firmware).unwrap();
            assert_eq!(release.name(), name);
            assert_eq!(release.target(), target);
            assert_eq!(release.path(), format!("SCRIPT/GRKU/{name}"));
            assert_eq!(release.rtos_path(), format!("C:\\SCRIPT\\GRKU\\{name}"));
            assert_eq!(FastRelease::of_path(&release.path()), Some(release));
            let install = name.replacen('F', "I", 1);
            assert_eq!(release.install_path(), format!("SCRIPT/GRKU/{install}"));
            assert_eq!(
                release.install_rtos_path(),
                format!("C:\\SCRIPT\\GRKU\\{install}")
            );
            assert_eq!(
                FastRelease::of_install_path(&release.install_path()),
                Some(release)
            );
            assert_eq!(FastRelease::of_path(&release.install_path()), None);
            assert_eq!(FastRelease::of_install_path(&release.path()), None);
        }
        assert!(FastRelease::new(&GR3, "1.11").is_err());
        assert_eq!(FastRelease::of_path("SCRIPT/GRKU/F588230.BIN"), None);
    }

    #[test]
    fn the_install_file_is_the_head_with_the_install_vector() {
        let release = FastRelease::new(&GR4, "1.20").unwrap();
        let file = crate::testing::fast_file(&release);
        let install = install_file(&file).unwrap();
        assert_eq!(install.len(), FAST_HEAD_SIZE);
        assert_eq!(install[..FAST_ENTRY_OFFSET], file[..FAST_ENTRY_OFFSET]);
        assert_eq!(install[FAST_ENTRY_OFFSET..], 0x54c00404_u32.to_le_bytes());
        assert_eq!(FAST_SCAN_VECTOR, 0x54c00400);
        // Only a head that calls the scan vector has an install file.
        assert!(install_file(&install).is_err());
        let mut other = file.clone();
        other[FAST_ENTRY_OFFSET] ^= 1;
        assert!(install_file(&other).is_err());
        assert!(check_fast_file(&release, &other).is_err());
        // The status word is the word before the entry word.
        assert_eq!(FAST_STATUS_INDEX, 254);
        assert_eq!(
            install[FAST_STATUS_OFFSET..FAST_ENTRY_OFFSET],
            998_u32.to_le_bytes()
        );
        let mut unmarked = file.clone();
        unmarked[FAST_STATUS_OFFSET] = 0;
        assert!(check_fast_file(&release, &unmarked).is_err());
    }

    #[test]
    #[ignore = "GRKU ships no fast-boot file (HANDOFF: card script only)"]
    fn the_install_file_has_the_sum_of_each_code_page() {
        let release = FastRelease::new(&GR4, "1.20").unwrap();
        let mut file = crate::testing::fast_file(&release);
        // 9 KB of code: three 4 KB pages, the last one short.
        let code: Vec<u8> = (0..9 * 1024).map(|i| (i * 7 + i / 251) as u8).collect();
        file.truncate(FAST_HEAD_SIZE);
        file.extend_from_slice(&code);
        let end = FAST_BASE + file.len() as u32;
        file[FAST_CODE_END_OFFSET..FAST_CODE_END_OFFSET + 4].copy_from_slice(&end.to_le_bytes());
        // Bytes after the end of the code (.data) do not count.
        file.extend_from_slice(&[0xa5; 64]);
        let install = install_file(&file).unwrap();
        assert_eq!(word_at(&install, FAST_PAGES_OFFSET), 3);
        assert_eq!(word_at(&install, FAST_SHIFT_OFFSET), 12);
        // The sum of the head: add each word to the sum rotated right by 27.
        let mut sum = 0u32;
        for word in code[8192..].as_chunks::<4>().0 {
            sum = u32::from_le_bytes(*word).wrapping_add(sum.rotate_right(27));
        }
        assert_eq!(word_at(&install, FAST_SUMS_OFFSET + 8), sum);
        assert_ne!(
            word_at(&install, FAST_SUMS_OFFSET),
            word_at(&install, FAST_SUMS_OFFSET + 4)
        );
        assert_eq!(word_at(&install, FAST_SUMS_OFFSET + 12), 0);
        // More code than the sums can hold in 4 KB pages takes larger pages.
        let mut large = file[..FAST_HEAD_SIZE].to_vec();
        large.resize(FAST_HEAD_SIZE + 600 * 1024, 1);
        let end = FAST_BASE + large.len() as u32;
        large[FAST_CODE_END_OFFSET..FAST_CODE_END_OFFSET + 4].copy_from_slice(&end.to_le_bytes());
        let install = install_file(&large).unwrap();
        assert_eq!(word_at(&install, FAST_SHIFT_OFFSET), 13);
        assert_eq!(word_at(&install, FAST_PAGES_OFFSET), 75);
        // A head without the end of its code, or with sums, has no install file.
        let mut unmarked = file.clone();
        unmarked[FAST_CODE_END_OFFSET..FAST_CODE_END_OFFSET + 4].fill(0);
        assert!(install_file(&unmarked).is_err());
        let mut past = file.clone();
        let beyond = FAST_BASE + file.len() as u32 + 4;
        past[FAST_CODE_END_OFFSET..FAST_CODE_END_OFFSET + 4].copy_from_slice(&beyond.to_le_bytes());
        assert!(install_file(&past).is_err());
        let mut summed = file.clone();
        summed[FAST_PAGES_OFFSET] = 1;
        assert!(install_file(&summed).is_err());
    }

    #[test]
    fn fast_files_need_their_path_and_runtime_build() {
        let release = FastRelease::new(&GR3, "2.20").unwrap();
        let file = crate::testing::fast_file(&release);
        check_fast_file(&release, &file).unwrap();
        let other = FastRelease::new(&GR4, "1.11").unwrap();
        assert!(check_fast_file(&other, &file).is_err());
        assert!(check_fast_file(&release, &file[..FAST_HEAD_SIZE]).is_err());
        let mut moved = file.clone();
        moved.drain(..FAST_HEAD_SIZE);
        assert!(check_fast_file(&release, &moved).is_err());
    }
}
