//! The loader script (`LOADER.TTL`): it waits for Linux and the camera, runs
//! SCAN and INSTALL, then stays resident to restore and save the state.

use super::*;
use crate::abi::{
    CONTROL_SERVICE, CONTROL_WORDS, CUE_PENDING, CUE_UPDATE_READY, DIAL_SET_WORDS,
    HOST_CONTROL_WORD, HOST_CUE_LABEL, HOST_DIAL_SETS, HOST_DIAL_SET_CHANGES, HOST_LOAD_CUE,
    HOST_PERSIST_WORD, HOST_PROCESSING_CALLS, HOST_PROFILE, HOST_RECIPE_CHANGES, HOST_UPDATE,
    HOST_UPDATE_VERSION, HOST_WLAN, MAILBOX_ARRAYS, MAILBOX_FAILED, MAILBOX_INSTALLED,
    MAILBOX_PLAN, MAILBOX_RESULT, MAILBOX_STARTED, MAILBOX_STATUS, MAILBOX_WORDS, PERSIST_CORE,
    PERSIST_EFFECTS, PERSIST_EFFECT_COUNT, PERSIST_EFFECT_WORDS, PERSIST_MODULES,
    PERSIST_MODULE_COUNT, PERSIST_MODULE_WORDS, PERSIST_READY, PERSIST_RELEASE, PERSIST_REQUEST,
    PERSIST_REVISION, PERSIST_WORDS, PLAN_COUNT, PLAN_HEADER_WORDS, PLAN_ICON_CHUNKS,
    PLAN_MODULE_TILES, PLAN_MODULE_WORDS, PROFILE, PROFILE_KINDS, PROFILE_MODULES,
    PROFILE_MODULE_SIZE, PROFILE_POINTS, PROFILE_SLOTS, PROFILE_SLOT_SIZE, UPDATE_CONFIRMED,
    UPDATE_READY, UPDATE_WAITING,
};
use crate::capabilities::{self, StateFile};
use crate::card::{DATA_FOLDER, LINUX_DIRECTORY, RTOS_PACKAGE_FOLDER};

/// The resident loader reads the selections at this interval while active. It
/// writes the state file when two reads in a row agree, so a change reaches
/// the card one to two intervals after the last change.
pub const STATE_POLL_MS: u32 = 2000;
/// When completely idle (no setting change and no active Wi-Fi/update service),
/// back off the resident poll interval to reduce RTOS wakeups while keeping
/// Wi-Fi activation responsive.
pub const STATE_IDLE_POLL_MS: u32 = 3000;
/// The resident loader requests an export of the settings only after a change
/// counter of the header moves, and once after this number of idle polls
/// (about 3 minutes at `STATE_IDLE_POLL_MS`): a change that no counter shows
/// still saves without waking the App task every minute.
pub const STATE_IDLE_POLLS: u32 = 60;
/// The service runs only while the Wi-Fi access point of the camera is on
/// (`HOST_WLAN`). At each poll, the resident loader compares that with the
/// service, which marks itself in its mailbox while it runs
/// (`CONTROL_SERVICE`): it runs `SCAN.SH serve` (`SCAN_SERVE_ARGUMENT`) to
/// start the service, or `SCAN.SH stop` (`SCAN_STOP_ARGUMENT`) to stop it, at
/// most at this many polls in a row: about a minute, the time that Linux
/// and the card can take after power-on. A request returns NG until Linux
/// and the card are ready; the script cannot see its result, nor a file on
/// the card, which the camera may write pictures to at that time.
pub const SERVE_POLLS: u32 = 30;
/// The resident loader looks for an update over Wi-Fi that waits for its
/// confirmation (`crate::card::REQUEST_FILE`) at every this many polls, about
/// 10 s, while the access point is on or an update shows: the look is a card
/// lookup, while the confirmation is a header word that it reads at each poll
/// (`update_script`).
pub const UPDATE_POLLS: u32 = 5;
/// In the development profile (runtime/profile.h), the resident loader
/// writes the counts of the core to `PROFILE.LOG` in the data folder after
/// this many polls, and clears them.
pub const PROFILE_POLLS: u32 = 5;

/// Polls for Linux and camera readiness instead of waiting a fixed time.
/// `lcmd` requests are synchronous: each returns after the Linux command ends,
/// or with NG when Linux is not ready. The loader repeats `SCAN.SH` after a
/// short pause until the one-shot start of the core answers
/// (runtime/installer.c): in the mailbox, its second script array, or in the
/// card files of earlier loaders, which the start writes after each post.
///
/// The only fixed wait comes before `lcmd_resp on`. The RTOS builds its host
/// command tables on a worker task after the script starts, and the
/// `lcmd_resp` handler writes through a null pointer until they exist, which
/// stops the camera at power-on. The script cannot ask for the tables. A wait
/// of 1 s or more before `lcmd_resp on` avoids the fault, so the loader waits
/// 2 s.
pub fn loader() -> Vec<u8> {
    loader_for(ICON_STRIDE)
}

/// The pause between SCAN requests while Linux has not mounted the card. A
/// request before the mount fails at once (about 15 ms), so the first SCAN
/// after the mount starts on average about half a period later. The loader
/// gives up after `SCAN_ATTEMPTS` requests, about 30 s.
pub const SCAN_POLL_MS: u32 = 50;
pub const SCAN_ATTEMPTS: u32 = 480;
/// The statuses that the loader writes to `INSTALL.ERR` itself
/// (`runtime/install_status.h`): SCAN wrote no plan, the plan header is not
/// valid, or INSTALL did not install. The next line has the attempts of the
/// step.
///
/// The loader writes the status of a step before its first request, and
/// removes the file after the install. A request can wait for Linux for the
/// rest of the power-on, so a status written after a request could never
/// reach the card. A failed SCAN or INSTALL replaces it with its own status.
pub const STATUS_LOADER_NO_PLAN: u32 = 60;
pub const STATUS_LOADER_BAD_PLAN: u32 = 61;
pub const STATUS_LOADER_NO_INSTALL: u32 = 62;
/// The status of an INSTALL whose rollback failed (`runtime/install_status.h`):
/// the firmware may keep some of the patches.
const STATUS_ROLLBACK_FAILED: u32 = 24;

/// The loader for a target with `icon_stride`-byte icon slots.
pub fn loader_for(icon_stride: usize) -> Vec<u8> {
    loader_with(icon_stride, &[])
}

/// The loader for a target with `icon_stride`-byte icon slots and the
/// fast-boot files of `fast` (`runtime::fastboot`).
///
/// The first two script arrays come before the planned arrays, as the
/// installer expects (`ARRAY_LEAD`): `ba`, the probe array, then `mb`, the
/// mailbox of the one-shot start (`abi::MAILBOX_FIELDS`). With fast-boot
/// files, the loader first asks the firmware for the probe words in `ba`. On
/// a firmware build with the fast-boot loader and a fast-boot file for its
/// release, the loader runs SCAN through that file and INSTALL through its
/// install file, with no Linux command and no wait. If that SCAN writes no
/// plan, or that INSTALL fails, the loader runs SCAN.SH and INSTALL.SH as on
/// the official firmware.
///
/// On the official firmware, SCAN.SH starts the core once, and the core
/// posts into the mailbox: that it started, the plan header, and the result
/// of INSTALL. The loader allocates the arrays of the plan and posts that
/// they exist. It also looks for the card files of each step, `PLAN.BIN`,
/// `INSTALL.OK`, and `INSTALL.ERR`, which the start writes after each post,
/// so a mailbox that the loader does not see costs only the time of those
/// writes. After each 10 s without a result, the loader sends INSTALL.SH,
/// which installs from the plan in RAM unless the start still runs.
pub fn loader_with(icon_stride: usize, fast: &[FastRelease]) -> Vec<u8> {
    let path = core_path;
    let (plan, done, failed) = (path("PLAN.BIN"), path("INSTALL.OK"), path("INSTALL.ERR"));
    let mut lines: Vec<String> = Vec::new();
    // The results of the last start. write_error replaces INSTALL.ERR.
    for name in ["PLAN.BIN", "PLAN.TMP", "INSTALL.OK", "INSTALL.LCK"] {
        lines.push(format!("filedelete '{}'", path(name)));
    }
    let mb = |offset: usize| format!("mb[{}]", offset / 4);
    lines.extend(["intdim ba 256".into(), format!("intdim mb {MAILBOX_WORDS}")]);
    // The words of the mailbox that the loader reads, 0 before the start
    // writes them, whatever the memory of the array held.
    for offset in [
        MAILBOX_PLAN,
        MAILBOX_RESULT,
        MAILBOX_STATUS,
        MAILBOX_STARTED,
        MAILBOX_ARRAYS,
    ] {
        lines.push(format!("{} = 0", mb(offset)));
    }
    lines.push("fast = 0".into());
    if !fast.is_empty() {
        lines.extend([
            // No planned array exists yet (check_arrays).
            "allocated = 0".into(),
            // Why the start does not use the fast-boot files (fast_log).
            format!("fastreason = {FAST_OFF_OFFICIAL}"),
            // The probe words stay 0 on the official firmware, whatever the
            // memory of the array held.
            "ba[0] = 0".into(),
            "ba[1] = 0".into(),
            "sendln 'SYS_buildinfo 0'".into(),
            format!("if ba[0] <> {FAST_PROBE_MAGIC} goto probed"),
            format!("fastreason = {FAST_OFF_INTERFACE}"),
            "fastinterface = ba[1]".into(),
            format!("if ba[1] <> {FAST_INTERFACE} goto probed"),
            format!("fastreason = {FAST_OFF_RELEASE}"),
            "release = ba[2] * 1000 + ba[3]".into(),
        ]);
        // A release runs its fast-boot file and its install file, so both
        // must be on the card.
        for (index, release) in fast.iter().enumerate() {
            let next = format!("probe{}", index + 1);
            lines.extend([
                format!("if release <> {} goto {next}", release.number()),
                format!("fastreason = {FAST_OFF_FILES}"),
                format!("filesearch '{}'", release.rtos_path()),
                format!("if result = 0 goto {next}"),
                format!("filesearch '{}'", release.install_rtos_path()),
                format!("if result <> 0 fast = {}", release.number()),
                format!(":{next}"),
            ]);
        }
        lines.extend([":probed".into(), "if fast = 0 call fast_log".into()]);
    }
    lines.extend([
        "attempts = 0".into(),
        format!("failure = {STATUS_LOADER_NO_PLAN}"),
        "call write_error".into(),
        format!("filesearch '{plan}'"),
        "if result != 0 goto reject".into(),
        format!("filesearch '{done}'"),
        "if result != 0 goto reject".into(),
    ]);
    if !fast.is_empty() {
        lines.extend([
            "if fast = 0 goto linux".into(),
            format!("ba[{FAST_STATUS_INDEX}] = {FAST_STATUS_NOT_READ}"),
        ]);
        for release in fast {
            lines.push(format!(
                "if fast = {} sendln 'SYS_memovr {} 0 call'",
                release.number(),
                release.rtos_path()
            ));
        }
        lines.extend([
            format!("faststatus = ba[{FAST_STATUS_INDEX}]"),
            format!("filesearch '{plan}'"),
            "if result != 0 goto plan_file".into(),
            format!("fastreason = {FAST_OFF_SCAN}"),
            "call fast_log".into(),
            "fast = 0".into(),
            ":linux".into(),
        ]);
    }
    lines.extend([
        // Wait for the host command tables of the RTOS before lcmd_resp.
        "mpause 2000".into(),
        "sendln 'lcmd_resp on'".into(),
        // Early requests fail before Linux mounts the card. The start says
        // that it runs, and then the loader only polls.
        "started = 0".into(),
        ":scan".into(),
        "if started <> 0 goto scan_posted".into(),
        format!("sendln 'lcmd sh {LINUX_DIRECTORY}/SCAN.SH'"),
        format!("started = {}", mb(MAILBOX_STARTED)),
        ":scan_posted".into(),
        format!("posted = {}", mb(MAILBOX_PLAN)),
        format!("if posted = {} goto plan_box", crate::abi::PLAN_MAGIC_VALUE),
        format!("filesearch '{plan}'"),
        "if result != 0 goto plan_file".into(),
        format!("posted = {}", mb(MAILBOX_RESULT)),
        format!("if posted = {MAILBOX_FAILED} goto start_failed"),
        "mpause 150".into(),
        "attempts = attempts + 1".into(),
        // About 150 s: Linux and the mount of the card take about 7 s, and
        // the scan of the first start after an install copies the effects
        // into the library and can search the relocation, which takes a
        // minute on GR IV. The loader does not shorten the wait on the word
        // of the start, which it may not see.
        "if attempts < 1000 goto scan".into(),
        "goto reject".into(),
        // The plan header from the mailbox: the words of `abi::PLAN_FIELDS`
        // after the magic word.
        ":plan_box".into(),
        format!("failure = {STATUS_LOADER_BAD_PLAN}"),
        format!("count = {}", mb(MAILBOX_PLAN + PLAN_COUNT)),
        format!("words = {}", mb(MAILBOX_PLAN + PLAN_HEADER_WORDS)),
        format!("chunks = {}", mb(MAILBOX_PLAN + PLAN_ICON_CHUNKS)),
        format!("modulewords = {}", mb(MAILBOX_PLAN + PLAN_MODULE_WORDS)),
        format!("moduletiles = {}", mb(MAILBOX_PLAN + PLAN_MODULE_TILES)),
        "goto plan_check".into(),
        // The plan header from the card, as the loaders before the one-shot
        // start read it, and after a fast-boot SCAN.
        ":plan_file".into(),
        format!("failure = {STATUS_LOADER_BAD_PLAN}"),
        format!("fileopen fh '{plan}' 0"),
        "if fh < 0 goto reject".into(),
        "call readword".into(),
        // The words of the plan header in order (`abi::PLAN_FIELDS`).
        format!(
            "if value != {} goto reject_close",
            crate::abi::PLAN_MAGIC_VALUE
        ),
        "call readword".into(),
        "count = value".into(),
        "call readword".into(),
        "words = value".into(),
        "call readword".into(),
        "chunks = value".into(),
        // The plan size, then the script words of the modules.
        "call readword".into(),
        "call readword".into(),
        "modulewords = value".into(),
        "call readword".into(),
        "moduletiles = value".into(),
        "fileclose fh".into(),
        ":plan_check".into(),
        "if count < 0 goto reject".into(),
        format!("if count > {MAX_COUNT} goto reject"),
        "if modulewords < 0 goto reject".into(),
        format!("if modulewords > {MODULE_ARRAY_WORDS} goto reject"),
        "if moduletiles < 0 goto reject".into(),
        format!("if moduletiles > {MODULE_TILES_MAX} goto reject"),
        format!(
            "expected = {} + count * {}",
            HEADER_SIZE / 4,
            RECORD_SIZE / 4
        ),
        "if words != expected goto reject".into(),
        format!(
            "expectedchunks = (count + moduletiles + {}) / {ICONS_PER_CHUNK}",
            HOST_ICON_COUNT + ICONS_PER_CHUNK - 1
        ),
        "if chunks != expectedchunks goto reject".into(),
    ]);
    if !fast.is_empty() {
        // A plan of the Linux SCAN after a failed fast-boot INSTALL: the
        // arrays exist, and the script cannot allocate them again.
        lines.push("if allocated <> 0 goto check_arrays".into());
    }
    lines.push("intdim registry words".into());
    for i in 0..MAX_CHUNKS {
        lines.extend([
            format!("if chunks <= {i} goto icons_ready"),
            format!(
                "items = count + moduletiles + {HOST_ICON_COUNT} - {}",
                i * ICONS_PER_CHUNK
            ),
            format!("if items > {ICONS_PER_CHUNK} items = {ICONS_PER_CHUNK}"),
            format!("iconwords = items * {}", icon_stride / 4),
            format!("intdim artwork{i} iconwords"),
        ]);
    }
    lines.extend([
        ":icons_ready".into(),
        // The modules (runtime/module_link.h) follow the icon chunks.
        "if modulewords <= 0 goto modules_ready".into(),
        "intdim modulecode modulewords".into(),
        ":modules_ready".into(),
        // The tail: the picture scratch, the profile table, and the curves.
        format!("intdim tailarea {TAIL_WORDS}"),
        // The text area: the menu text and the labels.
        format!("intdim textarea {TEXT_WORDS}"),
    ]);
    if !fast.is_empty() {
        lines.extend([
            "allocated = 1".into(),
            "hadcount = count".into(),
            "hadwords = words".into(),
            "hadchunks = chunks".into(),
            "hadmodwords = modulewords".into(),
            "hadmodtiles = moduletiles".into(),
            "goto arrays_ready".into(),
            ":check_arrays".into(),
            "if count <> hadcount goto reject".into(),
            "if words <> hadwords goto reject".into(),
            "if chunks <> hadchunks goto reject".into(),
            "if modulewords <> hadmodwords goto reject".into(),
            "if moduletiles <> hadmodtiles goto reject".into(),
            ":arrays_ready".into(),
        ]);
    }
    lines.extend([
        // The status of the step before the arrays are posted, so a failure
        // of the start replaces it. The start installs once the arrays
        // exist, and retries a native state that the camera still
        // initializes by itself. The fast-boot install file installs at each
        // request, every 0.1 s for 30 s, then every 10 s, so a later
        // shooting-mode start can still install.
        format!("failure = {STATUS_LOADER_NO_INSTALL}"),
        "call write_error".into(),
        format!("{} = 1", mb(MAILBOX_ARRAYS)),
        "attempts = 0".into(),
        "waits = 300".into(),
        ":install".into(),
    ]);
    if !fast.is_empty() {
        lines.push(format!("ba[{FAST_STATUS_INDEX}] = {FAST_STATUS_NOT_READ}"));
    }
    for release in fast {
        lines.push(format!(
            "if fast = {} sendln 'SYS_memovr {} 0 call'",
            release.number(),
            release.install_rtos_path()
        ));
    }
    let failed_install = if fast.is_empty() {
        "reject"
    } else {
        "install_failed"
    };
    if !fast.is_empty() {
        // An install file that did not run INSTALL fails as INSTALL does.
        lines.extend([
            format!("faststatus = ba[{FAST_STATUS_INDEX}]"),
            "if fast = 0 faststatus = 0".into(),
            format!("if faststatus >= {FAST_STATUS_NOT_RUN} goto install_not_run"),
        ]);
    }
    lines.extend([
        // The result of the one-shot start, from the mailbox or the card.
        format!("posted = {}", mb(MAILBOX_RESULT)),
        format!("if posted = {MAILBOX_INSTALLED} goto installed"),
        format!("if posted = {MAILBOX_FAILED} goto start_failed"),
        format!("filesearch '{done}'"),
        "if result != 0 goto installed".into(),
        // INSTALL replaces the status of the loader with its own when it fails.
        "call read_error".into(),
        format!("if errorstatus = {STATUS_LOADER_NO_INSTALL} goto install_wait"),
        format!("if errorstatus != 0 goto {failed_install}"),
        ":install_wait".into(),
        "mpause 100".into(),
        "attempts = attempts + 1".into(),
        "if fast <> 0 goto install_next".into(),
        // After each 10 s without a result, INSTALL.SH installs from the
        // plan in RAM, unless the start still runs.
        "watchdog = attempts % 100".into(),
        format!("if watchdog = 0 sendln 'lcmd sh {LINUX_DIRECTORY}/INSTALL.SH'"),
        ":install_next".into(),
        "if attempts > waits mpause 9500".into(),
        "goto install".into(),
        ":installed".into(),
        format!("filedelete '{failed}'"),
        // The resident part is a file of its own: the interpreter reads a
        // whole file when it includes it, and a loader of about 36 KB stopped
        // the start of a GR IV 1.11 with "mem error" before its first line
        // (GRKU 1.8.2). Without the file, GRKU stays installed but saves no
        // selection.
        format!("filesearch '{}'", core_path(RESIDENT_NAME)),
        "if result = 0 end".into(),
        format!("include '{}'", core_path(RESIDENT_NAME)),
        "end".into(),
        // The start stopped: its status, from the mailbox, replaces the
        // status of the step in INSTALL.ERR.
        ":start_failed".into(),
        format!("failure = {}", mb(MAILBOX_STATUS)),
        "if failure <= 0 goto reject".into(),
        "if failure > 99 goto reject".into(),
        "call write_error".into(),
        "goto reject".into(),
    ]);
    if !fast.is_empty() {
        lines.extend([
            // A failed fast-boot INSTALL: run SCAN and INSTALL through Linux
            // with the arrays of the first plan. Only a failed rollback
            // leaves the firmware changed, so it stops the loader.
            ":install_not_run".into(),
            "errorstatus = faststatus".into(),
            ":install_failed".into(),
            "if fast = 0 goto reject".into(),
            format!("if errorstatus = {STATUS_ROLLBACK_FAILED} goto reject"),
            "faststatus = errorstatus".into(),
            format!("fastreason = {FAST_OFF_INSTALL}"),
            "call fast_log".into(),
            "fast = 0".into(),
            format!("filedelete '{plan}'"),
            format!("filedelete '{}'", path("PLAN.TMP")),
            format!("filedelete '{}'", path("INSTALL.LCK")),
            "attempts = 0".into(),
            format!("failure = {STATUS_LOADER_NO_PLAN}"),
            "call write_error".into(),
            "goto linux".into(),
        ]);
    }
    lines.extend([
        ":reject_close".into(),
        "fileclose fh".into(),
        // The status of the step, unless SCAN or INSTALL wrote their own.
        ":reject".into(),
        "call read_error".into(),
        "if errorstatus = 0 goto reject_write".into(),
        format!("if errorstatus = {STATUS_LOADER_NO_PLAN} goto reject_write"),
        format!("if errorstatus = {STATUS_LOADER_NO_INSTALL} goto reject_write"),
        "goto reject_end".into(),
        ":reject_write".into(),
        "call write_error".into(),
        ":reject_end".into(),
        "dispstr 'GR_MODULE_LOADER_REJECTED'".into(),
        "end".into(),
        ":readword".into(),
        "value = 0".into(),
        "weight = 1".into(),
        "for byteindex 0 3".into(),
        "fileread fh 1 octet".into(),
        "if result != 0 goto reject_close".into(),
        "str2code bytevalue octet".into(),
        "value = value + bytevalue * weight".into(),
        "if byteindex < 3 weight = weight * 256".into(),
        "next".into(),
        "return".into(),
        // INSTALL.ERR from the RTOS, which needs no Linux: the status of the
        // step, then its attempts.
        ":write_error".into(),
        format!("filedelete '{failed}'"),
        format!("filecreate efh '{failed}'"),
        "if efh < 0 goto write_error_end".into(),
        "int2str line failure".into(),
        "filewriteln efh line".into(),
        "int2str line attempts".into(),
        "filewriteln efh line".into(),
    ]);
    // The third line: what the loader saw in the mailbox when it stopped,
    // for a device report. The start writes STARTED when it runs, PLAN
    // (the magic word GRM1) with the plan header, RESULT with the status,
    // and the loader ARRAYS when the arrays exist (abi::MAILBOX_FIELDS).
    lines.push("filewrite efh 'mailbox'".into());
    for (name, offset) in [
        ("started", MAILBOX_STARTED),
        ("plan", MAILBOX_PLAN),
        ("result", MAILBOX_RESULT),
        ("status", MAILBOX_STATUS),
        ("arrays", MAILBOX_ARRAYS),
    ] {
        lines.extend([
            format!("filewrite efh ' {name} '"),
            format!("mailword = {}", mb(offset)),
            "int2str line mailword".into(),
            "filewrite efh line".into(),
        ]);
    }
    lines.extend([
        "filewriteln efh ''".into(),
        "fileclose efh".into(),
        ":write_error_end".into(),
        "return".into(),
        // The status in INSTALL.ERR from its first two digits, or 0 without
        // the file. A `filereadln` of a last line without a newline blocks
        // the interpreter, so the bytes are read one by one.
        ":read_error".into(),
        "errorstatus = 0".into(),
        format!("fileopen efh '{failed}' 0"),
        "if efh < 0 goto read_error_end".into(),
        "fileread efh 1 octet".into(),
        "if result != 0 goto read_error_close".into(),
        "str2code bytevalue octet".into(),
        "errorstatus = (bytevalue - 48) * 10".into(),
        "fileread efh 1 octet".into(),
        "if result != 0 goto read_error_close".into(),
        "str2code bytevalue octet".into(),
        "errorstatus = errorstatus + bytevalue - 48".into(),
        ":read_error_close".into(),
        "fileclose efh".into(),
        ":read_error_end".into(),
        "return".into(),
    ]);
    if !fast.is_empty() {
        lines.extend(fast_log_script());
    }
    (lines.join("\r\n") + "\r\n").into_bytes()
}

/// The name of the resident part of the loader in the package folder.
pub const RESIDENT_NAME: &str = "RESIDENT.TTL";

/// The resident part of the loader (`RESIDENT_NAME`), which `loader_with`
/// includes after INSTALL: it restores and saves the selections
/// (`state_script`) and writes the development profile (`profile_script`).
/// It jumps only to its own labels, and it is the same for each build.
pub fn resident() -> Vec<u8> {
    resident_with(WIFI_SERVICE)
}

/// GRKU ships the Wi-Fi service off (no phone app yet): the resident part
/// then has none of its lines (`without_wifi`), so no poll asks Linux to
/// start `SERVE.BIN` and none looks for an update over Wi-Fi, and the
/// resident part stays below its size cap. Set it to `true` to build a
/// test package with the service; INSTALL also needs `SERVE.BIN` and
/// `GRKU/WIFI.ON` on the card before it opens the mailbox
/// (runtime/installer.c: `wifi_enabled`).
pub const WIFI_SERVICE: bool = false;

/// `resident`, with or without the lines of the Wi-Fi service.
pub fn resident_with(wifi: bool) -> Vec<u8> {
    let mut lines = state_script();
    lines.extend(profile_script());
    if !wifi {
        lines = without_wifi(lines);
    }
    (lines.join("\r\n") + "\r\n").into_bytes()
}

/// The resident lines without those of the Wi-Fi service: the setup from
/// `hasserve = 0` to `:resident_updated`, the services poll of each poll
/// (`services_poll`) and its subroutine `poll_services`, and the subroutines
/// `serve` and `update_poll` with `update_version`, which end the state part
/// (`state_script`). Without `svc`, an idle poll waits `STATE_IDLE_POLL_MS`.
fn without_wifi(lines: Vec<String>) -> Vec<String> {
    let index = |text: &str| lines.iter().position(|line| line == text);
    let setup = index("hasserve = 0").zip(index(":resident_updated"));
    let subroutines = index(":poll_services").zip(index(":profile_watch"));
    let poll: Vec<String> = services_poll();
    lines
        .iter()
        .enumerate()
        .filter(|(i, line)| {
            !setup.is_some_and(|(start, end)| (start..=end).contains(i))
                && !subroutines.is_some_and(|(start, end)| (start..end).contains(i))
                && !poll.contains(line)
                && line.as_str() != format!("if svc <> 0 pausems = {STATE_POLL_MS}")
        })
        .map(|(_, line)| line.clone())
        .collect()
}

/// Why a start with fast-boot files does not use them, or stops using them
/// (`fastreason`, `fast_log_script`): the official firmware, another
/// interface of the fast-boot firmware, a release without fast-boot files in
/// the package, a missing fast-boot or install file, or a failed SCAN or
/// INSTALL.
const FAST_OFF_OFFICIAL: u32 = 1;
const FAST_OFF_INTERFACE: u32 = 2;
const FAST_OFF_RELEASE: u32 = 3;
const FAST_OFF_FILES: u32 = 4;
const FAST_OFF_SCAN: u32 = 5;
const FAST_OFF_INSTALL: u32 = 6;

/// The subroutine `fast_log`: one line in the boot log (`BOOT_LOG`) of a
/// start that does not use its fast-boot files, with the reason. The person
/// sends the boot log with a report. A start that installs through the
/// fast-boot files writes no line, and every start with a line runs SCAN.SH,
/// which keeps the log short. The lines are:
///
/// - `fast-boot off: official firmware`
/// - `fast-boot off: interface N`
/// - `fast-boot RELEASE off: not in this package`
/// - `fast-boot RELEASE off: files missing`
/// - `fast-boot RELEASE scan STATUS, Linux used`
/// - `fast-boot RELEASE install STATUS, Linux used`
///
/// STATUS is that of `runtime/install_status.h`, `FAST_STATUS_NOT_RUN` when
/// the head did not run SCAN or INSTALL, or `FAST_STATUS_NOT_READ` when the
/// firmware did not read the file.
fn fast_log_script() -> Vec<String> {
    let log = format!("{DATA_FOLDER}\\{BOOT_LOG}");
    vec![
        ":fast_log".to_string(),
        format!("foldersearch '{DATA_FOLDER}'"),
        format!("if result = 0 foldercreate '{DATA_FOLDER}'"),
        format!("filesearch '{log}'"),
        "if result != 0 goto fast_log_append".into(),
        format!("filecreate lfh '{log}'"),
        "goto fast_log_opened".into(),
        ":fast_log_append".into(),
        format!("fileopen lfh '{log}' 1"),
        ":fast_log_opened".into(),
        "if lfh < 0 goto fast_log_end".into(),
        "filewrite lfh 'fast-boot'".into(),
        format!("if fastreason = {FAST_OFF_OFFICIAL} filewrite lfh ' off: official firmware'"),
        format!("if fastreason = {FAST_OFF_INTERFACE} filewrite lfh ' off: interface '"),
        format!("if fastreason = {FAST_OFF_INTERFACE} int2str line fastinterface"),
        format!("if fastreason = {FAST_OFF_INTERFACE} filewrite lfh line"),
        format!("if fastreason >= {FAST_OFF_RELEASE} filewrite lfh ' '"),
        format!("if fastreason >= {FAST_OFF_RELEASE} int2str line release"),
        format!("if fastreason >= {FAST_OFF_RELEASE} filewrite lfh line"),
        format!("if fastreason = {FAST_OFF_RELEASE} filewrite lfh ' off: not in this package'"),
        format!("if fastreason = {FAST_OFF_FILES} filewrite lfh ' off: files missing'"),
        format!("if fastreason = {FAST_OFF_SCAN} filewrite lfh ' scan '"),
        format!("if fastreason = {FAST_OFF_INSTALL} filewrite lfh ' install '"),
        format!("if fastreason >= {FAST_OFF_SCAN} int2str line faststatus"),
        format!("if fastreason >= {FAST_OFF_SCAN} filewrite lfh line"),
        format!("if fastreason >= {FAST_OFF_SCAN} filewrite lfh ', Linux used'"),
        "filewriteln lfh ''".into(),
        "fileclose lfh".into(),
        ":fast_log_end".into(),
        "return".into(),
    ]
}

/// The resident part of the loader: it restores the selections, then saves them
/// after each change.
///
/// The private header is the `registry` array, so the script reads and writes
/// it directly. A runtime error ends the script, and the interpreter then frees
/// the arrays that the hooks use. So each array index is checked before use,
/// and no expression divides by a value from the card or from the header.
fn state_script() -> Vec<String> {
    let word = |offset: usize| format!("registry[{}]", offset / 4);
    let state_keys = capabilities::state_keys();
    let keys = state_keys.iter().enumerate();

    // INSTALL captures revision 1 before hooks can change settings. Do not
    // take the current revision as saved: App may have changed it already.
    // Missing effects retain their on-card entries until a real change.
    let mut lines: Vec<String> = vec![
        ":resident".into(),
        "stateok = 1".into(),
        format!("foldersearch '{DATA_FOLDER}'"),
        format!("if result = 0 foldercreate '{DATA_FOLDER}'"),
        format!("foldersearch '{DATA_FOLDER}'"),
        "if result = 0 stateok = 0".into(),
    ];
    lines.extend([
        // Only a runtime with the service (`serve_script`) and a mailbox
        // within the module array starts and stops it.
        "hasserve = 0".into(),
        "running = 0".into(),
        "servepolls = 0".into(),
        "respon = 0".into(),
        format!("cword = registry[{}]", HOST_CONTROL_WORD / 4),
        "if cword < 1 goto resident_serve".into(),
        format!("if cword > modulewords - {CONTROL_WORDS} goto resident_serve"),
        format!("filesearch '{}'", core_path(serve_name())),
        "if result <> 0 hasserve = 1".into(),
        ":resident_serve".into(),
        "updatepolls = 0".into(),
        "updlooked = 0".into(),
        // The version file of an update that installed at this start, with no
        // update that waits, has done its work.
        format!(
            "filesearch '{}'",
            core_path(file_name(crate::card::VERSION_FILE))
        ),
        "if result = 0 goto resident_updated".into(),
        format!(
            "filesearch '{}'",
            core_path(file_name(crate::card::REQUEST_FILE))
        ),
        "if result <> 0 goto resident_updated".into(),
        format!(
            "filedelete '{}'",
            core_path(file_name(crate::card::VERSION_FILE))
        ),
        ":resident_updated".into(),
        "legacy = 0".into(),
        format!("export = {}", word(HOST_PERSIST_WORD)),
        "if modulewords <> 0 goto resident_export".into(),
        "if export <> 0 goto resident_export".into(),
        "legacy = 1".into(),
        ":resident_export".into(),
        "changes = 1".into(),
        format!("if legacy <> 0 changes = {}", word(HOST_STATE_CHANGES)),
        "saved = changes".into(),
        "last = changes".into(),
    ]);
    for file in [StateFile::Recipes, StateFile::DialSets] {
        let (changes, at, saved, _) = watch_names(file);
        lines.push(format!("{changes} = {}", word(at)));
        lines.push(format!("{saved} = 0"));
        lines.push(format!("{changes}last = {changes}"));
    }
    lines.extend([
        format!("filesearch '{}'", state_path(StateFile::Main, "TXT")),
        "if result = 0 saved = changes - 1".into(),
        // No sum of the counters is negative, so the first poll is complete.
        "hint = 0".into(),
        "quiet = 0 - 1".into(),
        "idle = 0".into(),
        format!("pausems = {STATE_POLL_MS}"),
        format!("profile = {}", word(HOST_PROFILE)),
        "if profile <> 0 goto profile_watch".into(),
    ]);
    lines.extend(watch_idle("watch"));
    lines.extend(watch_poll("watch"));

    // Save each file after a change of one of its keys. `filerename` cannot
    // replace a file, and its result is 0 for success and failure, so each
    // step checks the files. If power fails between the steps, the restore
    // reads the temporary file, so a save first makes that file the state
    // file: the save deletes the temporary file before it writes. A key with
    // the value 0 has no entry.
    for file in StateFile::ALL {
        let name = label(file);
        let (state, temporary) = (state_path(file, "TXT"), state_path(file, "TMP"));
        let main = file == StateFile::Main;
        let end = format!("save_{name}_end");
        let own: Vec<_> = keys.clone().filter(|(_, key)| key.file == file).collect();
        lines.extend([
            format!(":save_{name}"),
            format!("if stateok = 0 goto {end}"),
            if main {
                "call snapshot".into()
            } else {
                format!(":save_{name}_start")
            },
            format!("filesearch '{state}'"),
            format!("if result <> 0 goto save_{name}_write"),
            format!("filesearch '{temporary}'"),
            format!("if result = 0 goto save_{name}_write"),
            format!("filerename '{temporary}' '{state}'"),
            format!("filesearch '{state}'"),
            format!("if result = 0 goto {end}"),
            format!(":save_{name}_write"),
            format!("filedelete '{temporary}'"),
            format!("filecreate sfh '{temporary}'"),
            format!("if sfh < 0 goto {end}"),
        ]);
        for (i, key) in &own {
            lines.extend([
                format!("if value{i} = 0 goto save_key{i}"),
                format!("filewriteln sfh '{}'", state_key_id(&key.name)),
                format!("int2str line value{i}"),
                "filewriteln sfh line".into(),
                format!(":save_key{i}"),
            ]);
        }
        if main {
            // Every value comes from the same frozen export, including Fn
            // and module settings. No live registry read occurs during I/O.
            lines.extend([
                "pindex = 0".into(),
                ":save_parameters".into(),
                "if pindex >= pcount goto save_parameters_end".into(),
                "if legacy <> 0 goto save_legacy_parameters".into(),
                format!(
                    "pcode = {}",
                    persist_entry(PERSIST_EFFECTS, "pindex", PERSIST_EFFECT_WORDS, 0)
                ),
                format!(
                    "pvalue = {}",
                    persist_entry(PERSIST_EFFECTS, "pindex", PERSIST_EFFECT_WORDS, 1)
                ),
                format!(
                    "ptone = {}",
                    persist_entry(PERSIST_EFFECTS, "pindex", PERSIST_EFFECT_WORDS, 2)
                ),
                "goto save_parameter_values".into(),
                ":save_legacy_parameters".into(),
                "call legacy_parameters".into(),
                ":save_parameter_values".into(),
                "pkey = pcode".into(),
                "if pvalue = 0 goto save_toning".into(),
                format!("pkey = pkey + {PARAMETER_KEY_BASE}"),
                "int2str line pkey".into(),
                "filewriteln sfh line".into(),
                "int2str line pvalue".into(),
                "filewriteln sfh line".into(),
                ":save_toning".into(),
                "if ptone < 1 goto save_parameters_next".into(),
                "if ptone > 8 goto save_parameters_next".into(),
                "pkey = pcode".into(),
                format!("pkey = pkey + {TONING_KEY_BASE}"),
                "int2str line pkey".into(),
                "filewriteln sfh line".into(),
                "int2str line ptone".into(),
                "filewriteln sfh line".into(),
                ":save_parameters_next".into(),
                "pindex = pindex + 1".into(),
                "goto save_parameters".into(),
                ":save_parameters_end".into(),
                // Save zero too: a missing setting uses its declared default.
                "mindex = 0".into(),
                ":save_modules".into(),
                "if mindex >= mcount goto save_modules_end".into(),
                format!(
                    "mid = {}",
                    persist_entry(PERSIST_MODULES, "mindex", PERSIST_MODULE_WORDS, 0)
                ),
                format!(
                    "mvalue = {}",
                    persist_entry(PERSIST_MODULES, "mindex", PERSIST_MODULE_WORDS, 1)
                ),
                "if mid <= 0 goto save_modules_next".into(),
                "if mvalue < 0 goto save_modules_next".into(),
                "int2str line mid".into(),
                "filewriteln sfh line".into(),
                "int2str line mvalue".into(),
                "filewriteln sfh line".into(),
                ":save_modules_next".into(),
                "mindex = mindex + 1".into(),
                "goto save_modules".into(),
                ":save_modules_end".into(),
            ]);
        }
        if file == StateFile::Recipes {
            // The recipes, their names, the import hash, and the IDs: each
            // word that is not 0 (runtime/recipes.h), at its key
            // (state::recipe_key).
            let words = RECIPE_WORDS * RECIPE_SLOTS;
            let names = words + RECIPE_NAME_WORDS * RECIPE_SLOTS;
            lines.extend([
                "rindex = 0".into(),
                ":recipe_word".into(),
                format!("if rindex >= {RECIPE_STATE_WORDS} goto recipe_word_end"),
                format!("rvalue = registry[{} + rindex]", HOST_RECIPES / 4),
                "if rvalue <= 0 goto recipe_word_next".into(),
                format!("if rvalue > {RECIPE_VALUE_MAX} goto recipe_word_next"),
                format!("rkey = rindex % {RECIPE_WORDS}"),
                format!("rkey = rkey * {RECIPE_KEY_STRIDE}"),
                format!("rslot = rindex / {RECIPE_WORDS}"),
                format!("rkey = rkey + {RECIPE_KEY_BASE}"),
                "rkey = rkey + rslot".into(),
                format!("if rindex < {words} goto recipe_key"),
                format!("rkey = rindex - {names}"),
                format!("rkey = rkey + {RECIPE_IMPORTED_KEY}"),
                format!("if rindex >= {names} goto recipe_key"),
                format!("rslot = rindex - {words}"),
                format!("rkey = rslot % {RECIPE_NAME_WORDS}"),
                format!("rkey = rkey * {RECIPE_KEY_STRIDE}"),
                format!("rslot = rslot / {RECIPE_NAME_WORDS}"),
                format!("rkey = rkey + {RECIPE_NAME_KEY_BASE}"),
                "rkey = rkey + rslot".into(),
                ":recipe_key".into(),
                "int2str line rkey".into(),
                "filewriteln sfh line".into(),
                "int2str line rvalue".into(),
                "filewriteln sfh line".into(),
                ":recipe_word_next".into(),
                "rindex = rindex + 1".into(),
                "goto recipe_word".into(),
                ":recipe_word_end".into(),
            ]);
        }
        if file == StateFile::DialSets {
            // The words of the snapshot of each user mode that are not 0,
            // then those of what each user mode does, the word of P/Av/Tv/M
            // (runtime/mode_dial.h), and the copy of the switch, Enable at
            // Start, Distance Unit, and Uncropped RAW (runtime/manage.h), at their keys
            // (state::dial_set_key). The save of the recipe file has the same
            // variables, which keeps the variables of the script few.
            lines.extend([
                "rindex = 0".into(),
                ":set_word".into(),
                format!("if rindex >= {DIAL_SET_STATE_WORDS} goto set_word_end"),
                format!("rvalue = registry[{} + rindex]", HOST_DIAL_SETS / 4),
                "if rvalue <= 0 goto set_word_next".into(),
                format!("if rvalue > {DIAL_SET_VALUE_MAX} goto set_word_next"),
                format!("rkey = rindex / {DIAL_SET_WORDS}"),
                format!("rkey = rkey * {DIAL_SET_KEY_STRIDE}"),
                format!("rkey = rkey + {DIAL_SET_KEY_BASE}"),
                format!("rslot = rindex % {DIAL_SET_WORDS}"),
                "rkey = rkey + rslot".into(),
                "int2str line rkey".into(),
                "filewriteln sfh line".into(),
                "int2str line rvalue".into(),
                "filewriteln sfh line".into(),
                ":set_word_next".into(),
                "rindex = rindex + 1".into(),
                "goto set_word".into(),
                ":set_word_end".into(),
            ]);
        }
        let (_, at, saved, stamp) = watch_names(file);
        lines.push("fileclose sfh".into());
        if !main {
            // These files come from the header, not from a leased view: a
            // change during the write keeps the state file, and the next
            // polls save again.
            lines.push(format!("if registry[{}] <> {stamp} goto {end}", at / 4));
        }
        lines.extend([
            format!("filesearch '{temporary}'"),
            format!("if result = 0 goto {end}"),
            format!("filedelete '{state}'"),
            format!("filesearch '{state}'"),
            format!("if result != 0 goto {end}"),
            format!("filerename '{temporary}' '{state}'"),
            format!("filesearch '{state}'"),
            format!("if result = 0 goto {end}"),
        ]);
        lines.extend([
            format!("{saved} = {stamp}"),
            format!(":{end}"),
            "return".into(),
        ]);
    }

    // Core scalars and the subsequent effect/module loops share one lease.
    lines.push(":snapshot".into());
    lines.push("if legacy <> 0 goto legacy_snapshot".into());
    for (i, _) in keys {
        lines.push(format!("value{i} = {}", persist_word(PERSIST_CORE + i * 4)));
    }
    lines.push("return".into());
    lines.extend(persist_capture());
    lines.extend(legacy_capture());
    lines.extend([
        ":poll_services".into(),
        "if hasserve <> 0 call serve".into(),
        "call update_poll".into(),
        "return".into(),
    ]);
    lines.extend(serve_script());
    lines.extend(update_script());

    lines
}

/// The loader path of the profile file.
fn profile_path() -> String {
    format!("{DATA_FOLDER}\\PROFILE.LOG")
}

/// The development profile of the resident loader (runtime/profile.h). The
/// watch loop of the profile saves the state as the usual one does, and after
/// each `PROFILE_POLLS` polls appends a period to `PROFILE.LOG`: a line with
/// its number and the live-view frames, then a line for each counter slot
/// with calls: its name, the calls, the cycles, and the cycles of the largest
/// call. The loader clears each slot that it writes. The module names come
/// from the profile table, 8 ASCII bytes each.
fn profile_script() -> Vec<String> {
    let table = PROFILE / 4;
    let path = profile_path();
    let mut lines: Vec<String> = vec![
        ":profile_watch".into(),
        "ppolls = 0".into(),
        "pperiod = 0".into(),
        format!("pframes = registry[{}]", HOST_PROCESSING_CALLS / 4),
    ];
    // The module names: the bytes up to the first 0.
    for module in 0..PROFILE_MODULES {
        let base = table + module * PROFILE_MODULE_SIZE / 4 + 2;
        let end = format!("pnend{module}");
        lines.push(format!("pname{module} = ''"));
        for byte in 0..8 {
            lines.extend([
                format!(
                    "pc = (tailarea[{}] >> {}) and 255",
                    base + byte / 4,
                    byte % 4 * 8
                ),
                format!("if pc = 0 goto {end}"),
                "code2str ps pc".into(),
                format!("strconcat pname{module} ps"),
            ]);
        }
        lines.push(format!(":{end}"));
    }
    lines.extend([
        // A new file, or the end of the file of an earlier start.
        format!("filesearch '{path}'"),
        "if result != 0 goto profile_append".into(),
        format!("filecreate pfh '{path}'"),
        "goto profile_opened".into(),
        ":profile_append".into(),
        format!("fileopen pfh '{path}' 1"),
        ":profile_opened".into(),
        "if pfh < 0 goto profile_poll".into(),
        "filewriteln pfh 'GRKU profile: for each period, the live-view frames; for each point, calls, CPU cycles, and the cycles of the largest call'".into(),
        "fileclose pfh".into(),
        ":profile_poll".into(),
        format!("mpause {STATE_POLL_MS}"),
    ]);
    lines.extend(services_poll());
    lines.extend([
        "ppolls = ppolls + 1".into(),
        format!("if ppolls >= {PROFILE_POLLS} call profile_write"),
    ]);
    lines.extend(watch_poll("profile_poll"));
    lines.extend([
        ":profile_write".into(),
        "ppolls = 0".into(),
        "pperiod = pperiod + 1".into(),
        format!("pf = registry[{}]", HOST_PROCESSING_CALLS / 4),
        "pframe = pf - pframes".into(),
        "pframes = pf".into(),
        format!("fileopen pfh '{path}' 1"),
        "if pfh < 0 goto profile_write_end".into(),
        "filewrite pfh 'period '".into(),
        "int2str ps pperiod".into(),
        "filewrite pfh ps".into(),
        "filewrite pfh ' frames '".into(),
        "int2str ps pframe".into(),
        "filewriteln pfh ps".into(),
    ]);
    let mut slot_lines = |slot: usize, name: Vec<String>| {
        let at = table + (PROFILE_SLOTS + slot * PROFILE_SLOT_SIZE) / 4;
        let end = format!("profile_slot{slot}");
        lines.extend([
            format!("pc = tailarea[{at}]"),
            format!("if pc = 0 goto {end}"),
            format!("pcy = tailarea[{}]", at + 1),
            format!("pmx = tailarea[{}]", at + 2),
            format!("tailarea[{at}] = 0"),
            format!("tailarea[{}] = 0", at + 1),
            format!("tailarea[{}] = 0", at + 2),
        ]);
        lines.extend(name);
        for (value, last) in [("pc", false), ("pcy", false), ("pmx", true)] {
            lines.push(format!("int2str ps {value}"));
            lines.push("filewrite pfh ps".into());
            lines.push(if last {
                "filewriteln pfh ''".into()
            } else {
                "filewrite pfh ' '".into()
            });
        }
        lines.push(format!(":{end}"));
    };
    for (slot, (name, _)) in PROFILE_POINTS.iter().enumerate() {
        slot_lines(slot, vec![format!("filewrite pfh '{name} '")]);
    }
    for module in 0..PROFILE_MODULES {
        for (kind, (name, _)) in PROFILE_KINDS.iter().enumerate() {
            let slot = PROFILE_POINTS.len() + module * PROFILE_KINDS.len() + kind;
            slot_lines(
                slot,
                vec![
                    format!("filewrite pfh pname{module}"),
                    format!("filewrite pfh ' {name} '"),
                ],
            );
        }
    }
    lines.extend([
        "fileclose pfh".into(),
        ":profile_write_end".into(),
        "return".into(),
    ]);
    lines
}

/// The label stem of a state file in the loader.
fn label(file: StateFile) -> String {
    file.stem().to_ascii_lowercase()
}

/// The variables of the watch of a state file: its count of changes and the
/// header field of it, the count that the file has, and the count of the
/// save that runs.
fn watch_names(file: StateFile) -> (&'static str, usize, &'static str, &'static str) {
    match file {
        StateFile::Main => ("changes", HOST_STATE_CHANGES, "saved", "stamp"),
        StateFile::Recipes => ("rchanges", HOST_RECIPE_CHANGES, "rsaved", "rstamp"),
        StateFile::DialSets => ("dchanges", HOST_DIAL_SET_CHANGES, "dsaved", "dstamp"),
    }
}

/// A word of the bounded, immutable export in the module array.
fn persist_word(offset: usize) -> String {
    format!("modulecode[pbase + {}]", offset / 4)
}

fn persist_entry(offset: usize, index: &str, width: usize, field: usize) -> String {
    format!(
        "modulecode[pbase + {} + {index} * {width}]",
        offset / 4 + field
    )
}

/// The subroutine `serve`: start or stop the service with the access point
/// (`SERVE_POLLS`). The first poll comes one interval after the resident
/// loader starts, so `lcmd_resp on` comes more than 1 s after the script
/// starts (`loader`).
fn serve_script() -> Vec<String> {
    let scan = |argument: &str| format!("sendln 'lcmd sh {LINUX_DIRECTORY}/SCAN.SH {argument}'");
    vec![
        ":serve".into(),
        format!("wlan = registry[{}]", HOST_WLAN / 4),
        format!("running = modulecode[cword + {}]", CONTROL_SERVICE / 4),
        "if running <> 0 running = 1".into(),
        "if running = wlan goto serve_settled".into(),
        format!("if servepolls >= {SERVE_POLLS} return"),
        "servepolls = servepolls + 1".into(),
        "if respon = 0 sendln 'lcmd_resp on'".into(),
        "respon = 1".into(),
        "if wlan = 0 goto serve_stop".into(),
        scan(SCAN_SERVE_ARGUMENT),
        "return".into(),
        ":serve_stop".into(),
        scan(SCAN_STOP_ARGUMENT),
        "return".into(),
        ":serve_settled".into(),
        "servepolls = 0".into(),
        "return".into(),
    ]
}

/// The subroutine `update_poll`: an update over Wi-Fi (`runtime::update`). The
/// service writes its journal as `card::REQUEST_FILE`. The subroutine sets
/// GRKU_HOST_UPDATE to UPDATE_WAITING while that file is there, so GRKU
/// Settings shows the Update row. After the confirmation there
/// (UPDATE_CONFIRMED), it renames the file to `card::JOURNAL_FILE`, which the
/// startup script runs at the next power-on, and sets UPDATE_READY. An update
/// waits until the person confirms it or the service removes it; then it is
/// no longer shown. The service can replace the request between two looks:
/// the rename takes the request only when its version is the one that the
/// person confirmed, else that update waits again with its own version, and
/// the load cue tells it again in live view.
fn update_script() -> Vec<String> {
    let name = |path: &'static str| path.rsplit('/').next().unwrap();
    let request = core_path(name(crate::card::REQUEST_FILE));
    let journal = core_path(name(crate::card::JOURNAL_FILE));
    let version = core_path(name(crate::card::VERSION_FILE));
    let word = format!("registry[{}]", HOST_UPDATE / 4);
    let version_word = format!("registry[{}]", HOST_UPDATE_VERSION / 4);
    // The interpreter takes an assignment to an array element only on a line
    // of its own, not after `if`, so the subroutine jumps to those lines.
    vec![
        ":update_poll".into(),
        format!("updstate = {word}"),
        format!("if updstate = {UPDATE_CONFIRMED} goto update_confirmed"),
        // Only the service writes a request, and it runs only while the
        // access point is on: the card needs no look while it is off, after
        // the first look finds a request of an earlier start.
        "if updlooked = 0 goto update_count".into(),
        format!("updwlan = registry[{}] + updstate", HOST_WLAN / 4),
        "if updwlan = 0 return".into(),
        ":update_count".into(),
        "updatepolls = updatepolls + 1".into(),
        format!("if updatepolls < {UPDATE_POLLS} return"),
        "updatepolls = 0".into(),
        "updlooked = 1".into(),
        format!("filesearch '{request}'"),
        "if result <> 0 goto update_waits".into(),
        format!("if updstate = {UPDATE_WAITING} goto update_none"),
        // A ready update whose journal the service removed is gone.
        format!("if updstate <> {UPDATE_READY} return"),
        format!("filesearch '{journal}'"),
        "if result <> 0 return".into(),
        ":update_none".into(),
        format!("{word} = 0"),
        "return".into(),
        ":update_waits".into(),
        // A ready update that the service replaced waits again.
        format!("if updstate = {UPDATE_WAITING} return"),
        "call update_version".into(),
        // A confirmed update whose version changed waits again too.
        ":update_waits_again".into(),
        format!("{version_word} = updversion"),
        format!("{word} = {UPDATE_WAITING}"),
        // The load cue tells it again in live view: GRKU Update Ready.
        format!("registry[{}] = {CUE_UPDATE_READY}", HOST_CUE_LABEL / 4),
        format!("registry[{}] = {CUE_PENDING}", HOST_LOAD_CUE / 4),
        "return".into(),
        ":update_confirmed".into(),
        format!("filesearch '{request}'"),
        "if result = 0 goto update_renamed".into(),
        "call update_version".into(),
        format!("if updversion <> {version_word} goto update_waits_again"),
        format!("filerename '{request}' '{journal}'"),
        ":update_renamed".into(),
        format!("filesearch '{journal}'"),
        "if result = 0 goto update_none".into(),
        format!("{word} = {UPDATE_READY}"),
        "return".into(),
        // The version file has six digits (`card::VERSION_FILE`). The
        // interpreter reads a file one octet at a time, as `read_error` does.
        ":update_version".into(),
        "updversion = 0".into(),
        "updpair = 0".into(),
        format!("fileopen updfh '{version}' 0"),
        "if updfh < 0 goto update_version_end".into(),
        "for updindex 1 6".into(),
        "fileread updfh 1 octet".into(),
        "if result != 0 goto update_version_close".into(),
        "str2code upddigit octet".into(),
        "upddigit = upddigit - 48".into(),
        "if upddigit < 0 upddigit = 0".into(),
        "if upddigit > 9 upddigit = 0".into(),
        // Two digits each: the version packs as major << 16, minor << 8,
        // patch, which the runtime splits without a division.
        "updpair = updpair * 10 + upddigit".into(),
        "updodd = updindex and 1".into(),
        "if updodd = 0 updversion = updversion * 256 + updpair".into(),
        "if updodd = 0 updpair = 0".into(),
        "next".into(),
        ":update_version_close".into(),
        "fileclose updfh".into(),
        ":update_version_end".into(),
        "return".into(),
    ]
}

/// Request a view on the App task. A timeout leaves the request outstanding
/// for the next poll. Only the consumer releases a completed view, including
/// invalid views, so a delayed response cannot overwrite a view during I/O.
fn persist_capture() -> Vec<String> {
    vec![
        ":capture".into(),
        "captured = 0".into(),
        "if legacy <> 0 goto legacy_capture".into(),
        format!("if modulewords < {PERSIST_WORDS} return"),
        format!("pbase = registry[{}]", HOST_PERSIST_WORD / 4),
        "if pbase < 2 return".into(),
        format!("pmax = modulewords - {PERSIST_WORDS}"),
        "if pbase > pmax return".into(),
        format!("ticket = {}", persist_word(PERSIST_REQUEST)),
        format!("released = {}", persist_word(PERSIST_RELEASE)),
        "if ticket <> released goto capture_wait".into(),
        "if ticket = 2147483647 ticket = 0".into(),
        "ticket = ticket + 1".into(),
        format!("{} = ticket", persist_word(PERSIST_REQUEST)),
        ":capture_wait".into(),
        "attempts = 0".into(),
        ":capture_poll".into(),
        format!("ready = {}", persist_word(PERSIST_READY)),
        "if ready = ticket goto capture_ready".into(),
        "if attempts >= 5 return".into(),
        "mpause 50".into(),
        "attempts = attempts + 1".into(),
        "goto capture_poll".into(),
        ":capture_ready".into(),
        // A positive RTOS delay executes a system DMB. TTL has no barrier
        // instruction: synchronize after READY before loading its payload.
        "mpause 1".into(),
        format!("pcount = {}", persist_word(PERSIST_EFFECT_COUNT)),
        "if pcount < 0 goto capture_invalid".into(),
        format!("if pcount > {MAX_COUNT} goto capture_invalid"),
        format!("mcount = {}", persist_word(PERSIST_MODULE_COUNT)),
        "if mcount < 0 goto capture_invalid".into(),
        format!("if mcount > {MODULE_SETTINGS_MAX} goto capture_invalid"),
        format!("changes = {}", persist_word(PERSIST_REVISION)),
        "if changes <= 0 goto capture_invalid".into(),
        "captured = 1".into(),
        "return".into(),
        ":capture_invalid".into(),
        "call release_capture".into(),
        "return".into(),
        ":release_capture".into(),
        // Complete payload reads before App may reuse the buffer. Zero
        // delay returns early in the firmware and provides no barrier.
        "mpause 1".into(),
        format!("{} = ticket", persist_word(PERSIST_RELEASE)),
        "return".into(),
    ]
}

/// Without listed modules INSTALL creates no services or module array and
/// installs no menu/dial hooks. Preserve this older core/effect-only path.
fn legacy_capture() -> Vec<String> {
    let word = |offset: usize| format!("registry[{}]", offset / 4);
    let record = |index: &str, offset: usize| {
        format!(
            "registry[{} + {index} * {} + {}]",
            HEADER_SIZE / 4,
            RECORD_SIZE / 4,
            offset / 4
        )
    };
    let mut lines = vec![
        ":legacy_capture".into(),
        format!("changes = {}", word(HOST_STATE_CHANGES)),
        format!("pcount = {}", word(HOST_COUNT)),
        "if pcount < 0 pcount = 0".into(),
        format!("if pcount > {MAX_COUNT} pcount = 0"),
        "mcount = 0".into(),
        "captured = 1".into(),
        "return".into(),
        ":legacy_snapshot".into(),
        "value0 = 0".into(),
        "if pcount < 1 goto legacy_values".into(),
        format!("offset = {} - {}", word(HOST_ACTIVE), word(HOST_RECORDS)),
        "if offset < 0 goto legacy_values".into(),
        format!("rest = offset % {RECORD_SIZE}"),
        "if rest <> 0 goto legacy_values".into(),
        format!("index = offset / {RECORD_SIZE}"),
        "if index >= pcount goto legacy_values".into(),
        format!("value0 = {} and 65535", record("index", RECORD_CODE)),
        ":legacy_values".into(),
    ];
    for (i, key) in capabilities::state_keys().iter().enumerate() {
        if let Some(offset) = key.word {
            lines.push(format!("value{i} = {}", word(offset)));
        }
    }
    lines.extend([
        "return".into(),
        ":legacy_parameters".into(),
        format!("pcode = {} and 32767", record("pindex", RECORD_CODE)),
        format!("pw0 = {}", record("pindex", RECORD_PARAMETERS)),
        format!("pw1 = {}", record("pindex", RECORD_PARAMETERS + 4)),
        format!("pw2 = {}", record("pindex", RECORD_PARAMETERS + 8)),
        "pvalue = 0".into(),
    ]);
    for digit in (0..PARAMETER_COUNT).rev() {
        lines.extend([
            format!("pdigit = (pw{} >> {}) and 255", digit / 4, digit % 4 * 8),
            "if pdigit > 8 pdigit = 0".into(),
            "pvalue = pvalue * 9 + pdigit".into(),
        ]);
    }
    lines.extend([
        format!(
            "ptone = ({} >> {}) and 255",
            record("pindex", RECORD_TONING & !3),
            RECORD_TONING % 4 * 8
        ),
        "return".into(),
    ]);
    lines
}

/// The idle loop of the resident loader. An export costs a request to the App
/// task and about 60 script lines, so a poll asks for one only when the sum
/// of the change counters differs from `quiet`, its value at the last poll
/// that left nothing to save. Each counter only grows, so the sum moves with
/// each of them. The export revision still decides what the loader saves.
fn watch_idle(name: &str) -> Vec<String> {
    let counters = StateFile::ALL
        .map(|file| format!("registry[{}]", watch_names(file).1 / 4))
        .join(" + ");
    let mut lines = vec![format!(":{name}"), "mpause pausems".into()];
    // Each poll, also an idle one: the service start and the update
    // confirmation do not wait for a change of the settings.
    lines.extend(services_poll());
    lines.extend([
        format!("hint = {counters}"),
        format!("if hint <> quiet idle = {STATE_IDLE_POLLS}"),
        "idle = idle + 1".into(),
        format!("pausems = {STATE_IDLE_POLL_MS}"),
        format!("if svc <> 0 pausems = {STATE_POLL_MS}"),
        format!("if idle <= {STATE_IDLE_POLLS} goto {name}"),
        format!("pausems = {STATE_POLL_MS}"),
        "idle = 0".into(),
        // A poll that leaves a save pending keeps the next polls complete.
        "quiet = hint - 1".into(),
    ]);
    lines
}

/// The lines of a poll that call the service start (`serve_script`) and the
/// update poll (`update_script`). The interpreter looks up the label of each
/// call from the start of the script, which costs more than the rest of an
/// idle poll, so a poll calls them only when one of them can have work: the
/// access point is on, the service runs, an update shows, `serve` counts its
/// polls, or the first look at the card for an update has not come. Else
/// `serve` and `update_poll` return at once and change nothing.
fn services_poll() -> Vec<String> {
    vec![
        format!(
            "svc = registry[{}] + registry[{}] + servepolls + 1 - updlooked",
            HOST_WLAN / 4,
            HOST_UPDATE / 4
        ),
        format!(
            "if hasserve <> 0 running = modulecode[cword + {}]",
            CONTROL_SERVICE / 4
        ),
        "if running <> 0 svc = 1".into(),
        "if svc <> 0 call poll_services".into(),
    ]
}

/// Debounce each file independently. Temporary U-mode edits neither change
/// the main export revision nor postpone its save. Release the export on
/// every completed capture, including a skipped or failed save.
///
/// INSTALL takes the settings of the copy in the file of the user modes
/// (`read_manage_copy`) before the main file, and each change of them moves
/// the count of that file. So that file saves first, and the main file waits
/// while it has a change to save: a power loss between the two saves then
/// leaves a copy that is not older than the main file.
fn watch_poll(name: &str) -> Vec<String> {
    let mut lines = vec!["call capture".into()];
    // The recipe file waits while the file of the user modes has a change,
    // until that file has saved once: a recipe file of GRKU 1.8.6 holds the
    // GRKU Off of U1 to U3, which INSTALL moves into the file of the user
    // modes (runtime/install_recipes.h), and a rewrite of the recipe file
    // drops it.
    let watch = |lines: &mut Vec<String>, file: StateFile| {
        let (changes, at, saved, stamp) = watch_names(file);
        let next = format!("{name}_{}_saved", label(file));
        lines.extend([
            format!("{changes} = registry[{}]", at / 4),
            format!("if {changes} <> {changes}last goto {next}"),
            format!("if {changes} = {saved} goto {next}"),
        ]);
        if file == StateFile::Recipes {
            let (dial, _, dial_saved, _) = watch_names(StateFile::DialSets);
            // Only until its first save: later the files save apart.
            lines.extend([
                format!("dwait = {dial}"),
                format!("if {dial_saved} <> 0 dwait = 0"),
                format!("if dwait <> 0 goto {next}"),
            ]);
        }
        lines.extend([
            format!("{stamp} = {changes}"),
            format!("call save_{}", label(file)),
            format!(":{next}"),
            format!("{changes}last = {changes}"),
        ]);
    };
    watch(&mut lines, StateFile::DialSets);
    lines.extend([
        format!("if captured = 0 goto {name}_state_saved"),
        format!("if changes <> last goto {name}_state_release"),
        format!("if changes = saved goto {name}_state_release"),
        format!("if dchanges <> dsaved goto {name}_state_release"),
        "stamp = changes".into(),
        "call save_state".into(),
        format!(":{name}_state_release"),
        "last = changes".into(),
        format!("if legacy <> 0 goto {name}_state_saved"),
        "call release_capture".into(),
        format!(":{name}_state_saved"),
    ]);
    watch(&mut lines, StateFile::Recipes);
    // Nothing is left to save: the next polls wait for a counter.
    lines.push(format!("if captured = 0 goto {name}"));
    for file in StateFile::ALL {
        let (changes, _, saved, _) = watch_names(file);
        lines.push(format!("if {changes} <> {saved} goto {name}"));
    }
    lines.extend(["quiet = hint".into(), format!("goto {name}")]);
    lines
}

/// The loader path of a state file with the extension `extension`.
fn state_path(file: StateFile, extension: &str) -> String {
    format!("{DATA_FOLDER}\\{}.{extension}", file.stem())
}

/// The name of a card file of the package folder, after its folder.
fn file_name(path: &'static str) -> &'static str {
    path.rsplit('/').next().unwrap()
}

/// The name of the service file in the package folder (`crate::card::SERVE_FILE`).
fn serve_name() -> &'static str {
    crate::card::SERVE_FILE
        .rsplit('/')
        .next()
        .expect("a file name")
}

/// The loader path of a file of the package folder.
pub(super) fn core_path(name: &str) -> String {
    format!("{RTOS_PACKAGE_FOLDER}\\{name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A runtime error ends the script and frees the arrays, so the resident
    /// part must not index outside the header or divide by a variable.
    #[test]
    fn the_resident_script_cannot_stop_on_its_own_arithmetic() {
        let script = state_script().join("\n");
        let recipes = format!("{} + rindex", HOST_RECIPES / 4);
        let sets = format!("{} + rindex", HOST_DIAL_SETS / 4);
        let record = |index: &str, offset: usize| {
            format!(
                "{} + {index} * {} + {}",
                HEADER_SIZE / 4,
                RECORD_SIZE / 4,
                offset / 4
            )
        };
        let allowed = [
            recipes.clone(),
            sets.clone(),
            record("index", RECORD_CODE),
            record("pindex", RECORD_CODE),
            record("pindex", RECORD_PARAMETERS),
            record("pindex", RECORD_PARAMETERS + 4),
            record("pindex", RECORD_PARAMETERS + 8),
            record("pindex", RECORD_TONING & !3),
        ];
        for (at, _) in script.match_indices("registry[") {
            let index = &script[at + 9..];
            let index = &index[..index.find(']').unwrap()];
            match index.parse::<usize>() {
                Ok(word) => assert!(word < HEADER_SIZE / 4, "registry[{word}]"),
                Err(_) => assert!(allowed.iter().any(|a| a == index), "registry[{index}]"),
            }
        }
        for line in script.lines() {
            for operator in [" / ", " % "] {
                if let Some(at) = line.find(operator) {
                    let divisor = line[at + 3..].split_whitespace().next().unwrap();
                    assert!(
                        divisor.parse::<u32>().is_ok_and(|value| value > 0),
                        "{line}"
                    );
                }
            }
        }
        // A `filereadln` of a last line without a newline blocks the interpreter.
        assert!(!script.contains("filereadln"));
        // Bound the complete buffer before any access, then bound each
        // variable-length table before the save loops can consume it.
        let capture = persist_capture();
        let first_read = capture
            .iter()
            .position(|line| line.contains("modulecode["))
            .unwrap();
        assert!(at(&capture, "if pbase > pmax return") < first_read);
        assert!(capture.contains(&format!("pmax = modulewords - {PERSIST_WORDS}")));
        assert!(capture.contains(&format!("if pcount > {MAX_COUNT} goto capture_invalid")));
        assert!(capture.contains(&format!(
            "if mcount > {MODULE_SETTINGS_MAX} goto capture_invalid"
        )));
        assert!(capture.contains(&"if pcount < 0 goto capture_invalid".into()));
        assert!(capture.contains(&"if mcount < 0 goto capture_invalid".into()));
        assert_eq!(script.matches("if pindex >= pcount goto").count(), 1);
        assert_eq!(script.matches("if mindex >= mcount goto").count(), 1);
        const {
            assert!(PERSIST_EFFECTS / 4 + MAX_COUNT * PERSIST_EFFECT_WORDS <= PERSIST_WORDS);
            assert!(
                PERSIST_MODULES / 4 + MODULE_SETTINGS_MAX * PERSIST_MODULE_WORDS <= PERSIST_WORDS
            );
        }
        // Each recipe index is below RECIPE_STATE_WORDS, which ends in the
        // header.
        assert!(script.contains(&format!(
            "if rindex >= {RECIPE_STATE_WORDS} goto recipe_word_end"
        )));
        const { assert!(HOST_RECIPES / 4 + RECIPE_STATE_WORDS <= HEADER_SIZE / 4) };
        // The names, the import hash, and the IDs follow the recipe words, so
        // one run of words holds them.
        const {
            assert!(crate::abi::HOST_RECIPE_NAMES == HOST_RECIPES + 4 * RECIPE_WORDS * RECIPE_SLOTS)
        };
        const {
            assert!(
                crate::abi::HOST_RECIPE_IMPORTED
                    == crate::abi::HOST_RECIPE_NAMES + 4 * RECIPE_NAME_WORDS * RECIPE_SLOTS
            )
        };
        const {
            use crate::abi::{HOST_RECIPE_IDS, HOST_RECIPE_IMPORTED};
            assert!(HOST_RECIPE_IDS == HOST_RECIPE_IMPORTED + 4);
            assert!(HOST_RECIPE_IDS / 4 + RECIPE_SLOTS == HOST_RECIPES / 4 + RECIPE_STATE_WORDS)
        };
        assert_eq!(script.matches(&recipes).count(), 1);
        // Each index of the settings of the user modes is below
        // DIAL_SET_STATE_WORDS, which ends in the header with the copy of
        // the switch, Enable at Start, Distance Unit, and Uncropped RAW.
        assert!(script.contains(&format!(
            "if rindex >= {DIAL_SET_STATE_WORDS} goto set_word_end"
        )));
        const {
            assert!(
                HOST_DIAL_SETS / 4 + DIAL_SET_STATE_WORDS
                    == crate::abi::HOST_MANAGE_COPY / 4 + crate::abi::MANAGE_COPY_WORDS
                    && HOST_DIAL_SETS / 4 + DIAL_SET_STATE_WORDS <= HEADER_SIZE / 4
            )
        };
        assert_eq!(script.matches(&sets).count(), 1);
    }

    /// The resident loader starts the service while the access point is on
    /// and stops it when the access point goes off, at most SERVE_POLLS
    /// requests in a row, after `lcmd_resp on`. A runtime without the service
    /// or a mailbox makes no request.
    #[test]
    fn the_resident_script_runs_the_service_with_the_access_point() {
        let script = state_script();
        let gate = at(&script, "hasserve = 0");
        let checked = at(&script, "if result <> 0 hasserve = 1");
        assert_eq!(
            script[checked - 1],
            "filesearch 'C:\\SCRIPT\\GRKU\\SERVE.BIN'"
        );
        assert!(
            script[gate..checked]
                .iter()
                .filter(|line| line.contains("goto resident_serve"))
                .count()
                == 2
        );
        let watch = at(&script, ":watch");
        assert!(checked < watch);
        assert_eq!(script[watch + 2..watch + 6], services_poll());
        let poll = at(&script, ":poll_services");
        assert_eq!(script[poll + 1], "if hasserve <> 0 call serve");
        let serve = &script[at(&script, ":serve")..at(&script, ":serve_settled") + 3];
        let line = |text: &str| serve.iter().position(|line| line == text).unwrap();
        let resp = line("if respon = 0 sendln 'lcmd_resp on'");
        let start = line("sendln 'lcmd sh /media/storage1/SCRIPT/GRKU/SCAN.SH serve'");
        let stop = line("sendln 'lcmd sh /media/storage1/SCRIPT/GRKU/SCAN.SH stop'");
        assert!(
            line("if running = wlan goto serve_settled")
                < line(&format!("if servepolls >= {SERVE_POLLS} return"))
        );
        assert!(line(&format!("if servepolls >= {SERVE_POLLS} return")) < resp);
        assert!(
            resp < line("if wlan = 0 goto serve_stop")
                && line("if wlan = 0 goto serve_stop") < start
        );
        assert!(start < line(":serve_stop") && line(":serve_stop") < stop);
        assert_eq!(serve[serve.len() - 2], "servepolls = 0");
        // The subroutine follows a return, so no path falls into it.
        assert_eq!(script[at(&script, ":serve") - 1], "return");
    }

    /// The resident loader shows an update over Wi-Fi that waits, renames its
    /// journal after the confirmation, and keeps an update that nobody
    /// confirmed. It looks at the card only at every UPDATE_POLLS polls, and
    /// reads the confirmation at each poll.
    #[test]
    fn the_resident_script_makes_a_confirmed_update_run_at_the_next_start() {
        let script = state_script();
        let watch = at(&script, ":watch");
        assert_eq!(
            script[at(&script, ":poll_services") + 2],
            "call update_poll"
        );
        assert!(at(&script, "updatepolls = 0") < watch);
        assert!(!script.iter().any(|line| line.contains("updatelooks")));
        let word = format!("registry[{}]", HOST_UPDATE / 4);
        let update = at(&script, ":update_poll");
        assert_eq!(script[update - 1], "return");
        let body = &script[update..];
        let line = |text: &str| at(body, text);
        // The confirmation, a header word, at each poll; the card only at
        // every UPDATE_POLLS polls.
        assert!(
            line(&format!(
                "if updstate = {UPDATE_CONFIRMED} goto update_confirmed"
            )) < line(&format!("if updatepolls < {UPDATE_POLLS} return"))
        );
        assert!(
            line(&format!("if updatepolls < {UPDATE_POLLS} return"))
                < line("filesearch 'C:\\SCRIPT\\GRKU\\COMMIT.REQ'")
        );
        // After the first look, the card only while the access point is on
        // or an update shows.
        assert!(
            line(&format!("updwlan = registry[{}] + updstate", HOST_WLAN / 4))
                < line(&format!("if updatepolls < {UPDATE_POLLS} return"))
        );
        let waits = line(":update_waits");
        assert_eq!(
            body[waits..waits + 9],
            [
                ":update_waits".to_owned(),
                format!("if updstate = {UPDATE_WAITING} return"),
                "call update_version".into(),
                ":update_waits_again".into(),
                format!("registry[{}] = updversion", HOST_UPDATE_VERSION / 4),
                format!("{word} = {UPDATE_WAITING}"),
                format!("registry[{}] = {CUE_UPDATE_READY}", HOST_CUE_LABEL / 4),
                format!("registry[{}] = {CUE_PENDING}", HOST_LOAD_CUE / 4),
                "return".into(),
            ]
        );
        // At the start after an update installed, the version file goes.
        let updated = at(&script, ":resident_updated");
        assert!(updated < watch);
        assert_eq!(
            script[updated - 5..updated],
            [
                "filesearch 'C:\\SCRIPT\\GRKU\\COMMIT.VER'".to_owned(),
                "if result = 0 goto resident_updated".into(),
                "filesearch 'C:\\SCRIPT\\GRKU\\COMMIT.REQ'".into(),
                "if result <> 0 goto resident_updated".into(),
                "filedelete 'C:\\SCRIPT\\GRKU\\COMMIT.VER'".into(),
            ]
        );
        // The version of the update, before the row shows.
        let version = line(":update_version");
        assert_eq!(
            body[version + 3],
            "fileopen updfh 'C:\\SCRIPT\\GRKU\\COMMIT.VER' 0"
        );
        assert_eq!(body[line(":update_version_end") + 1], "return");
        // After the confirmation, the journal runs at the next start: the
        // request of the confirmed version only, else it waits again.
        let confirmed = line(":update_confirmed");
        assert_eq!(
            body[confirmed..confirmed + 11],
            [
                ":update_confirmed".to_owned(),
                "filesearch 'C:\\SCRIPT\\GRKU\\COMMIT.REQ'".into(),
                "if result = 0 goto update_renamed".into(),
                "call update_version".into(),
                format!(
                    "if updversion <> registry[{}] goto update_waits_again",
                    HOST_UPDATE_VERSION / 4
                ),
                "filerename 'C:\\SCRIPT\\GRKU\\COMMIT.REQ' 'C:\\SCRIPT\\GRKU\\COMMIT.TTL'".into(),
                ":update_renamed".into(),
                "filesearch 'C:\\SCRIPT\\GRKU\\COMMIT.TTL'".into(),
                "if result = 0 goto update_none".into(),
                format!("{word} = {UPDATE_READY}"),
                "return".into(),
            ]
        );
        assert!(crate::card::REQUEST_FILE.ends_with("/COMMIT.REQ"));
        assert!(crate::card::JOURNAL_FILE.ends_with("/COMMIT.TTL"));
    }

    /// The interpreter stops at a variable that has the name of a label
    /// ("Type mismatch"): no script names a variable as a label.
    #[test]
    fn no_script_names_a_variable_as_a_label() {
        let fast = FastRelease::new(&crate::camera::GR3, "2.21").unwrap();
        for script in [loader(), loader_with(ICON_STRIDE, &[fast]), resident()] {
            let text = String::from_utf8(script).unwrap();
            let labels: std::collections::BTreeSet<&str> = text
                .lines()
                .filter_map(|line| line.strip_prefix(':'))
                .collect();
            for line in text.lines() {
                let statement = match line.strip_prefix("if ") {
                    Some(rest) => rest.splitn(4, ' ').nth(3).unwrap_or_default(),
                    None => line,
                };
                if let Some((target, _)) = statement.split_once(" = ") {
                    let name = target.split('[').next().unwrap_or_default();
                    assert!(!labels.contains(name), "{line}");
                }
            }
        }
    }

    /// The interpreter takes an assignment to an array element only on a line
    /// of its own: no script assigns one after `if`.
    #[test]
    fn no_script_assigns_an_array_element_after_if() {
        let fast = FastRelease::new(&crate::camera::GR3, "2.21").unwrap();
        for script in [loader(), loader_with(ICON_STRIDE, &[fast]), resident()] {
            for line in String::from_utf8(script).unwrap().lines() {
                let Some(rest) = line.strip_prefix("if ") else {
                    continue;
                };
                let statement = rest.splitn(4, ' ').nth(3).unwrap_or_default();
                let target = statement.split(" = ").next().unwrap_or_default();
                assert!(
                    !(statement.contains(" = ") && target.contains('[')),
                    "{line}"
                );
            }
        }
    }

    /// The main file follows only its immutable content revision. Other
    /// files and temporary U-mode changes cannot starve its debounce. The
    /// copy in USERMODE.TXT saves before STATE.TXT and holds it back while
    /// the copy waits, so INSTALL never reads a copy older than STATE.TXT.
    #[test]
    fn the_resident_script_saves_after_the_selections_settle() {
        let script = state_script();
        let start = at(&script, ":watch");
        assert_eq!(script[start + watch_idle("watch").len()], "call capture");
        assert!(!script
            .iter()
            .any(|line| line.contains("hold") || line.contains("total =")));
        for (name, poll) in [
            ("watch", watch_poll("watch")),
            ("profile_poll", watch_poll("profile_poll")),
        ] {
            let save = at(&poll, "call save_state");
            assert!(
                at(
                    &poll,
                    &format!("if changes <> last goto {name}_state_release")
                ) < save
            );
            assert!(
                at(
                    &poll,
                    &format!("if changes = saved goto {name}_state_release")
                ) < save
            );
            let release = at(&poll, "call release_capture");
            assert!(save < release);
            assert!(
                at(
                    &poll,
                    &format!("if dchanges <> dsaved goto {name}_state_release")
                ) < save
            );
            for file in [StateFile::Recipes, StateFile::DialSets] {
                let (changes, offset, saved, _) = watch_names(file);
                let read = at(&poll, &format!("{changes} = registry[{}]", offset / 4));
                match file {
                    StateFile::DialSets => assert!(read < save),
                    _ => assert!(release < read),
                }
                assert_eq!(
                    poll[read + 1],
                    format!(
                        "if {changes} <> {changes}last goto {name}_{}_saved",
                        label(file)
                    )
                );
                assert_eq!(
                    poll[read + 2],
                    format!("if {changes} = {saved} goto {name}_{}_saved", label(file))
                );
                assert!(script[..start].contains(&format!("{saved} = 0")));
                assert!(script[..start].contains(&format!("{changes}last = {changes}")));
            }
        }
        // INSTALL's baseline is fixed even if App edits occur before resident.
        assert!(script[..start].contains(&"changes = 1".into()));
        assert!(script[..start].contains(&"saved = changes".into()));
        assert!(script[..start].contains(&"last = changes".into()));
        for file in StateFile::ALL {
            let (_, _, saved, stamp) = watch_names(file);
            let ack = at(&script, &format!("{saved} = {stamp}"));
            assert_eq!(
                script[ack - 1],
                format!("if result = 0 goto save_{}_end", label(file))
            );
            assert_eq!(
                script[ack - 2],
                format!("filesearch '{}'", state_path(file, "TXT"))
            );
        }
    }

    /// An idle poll reads the change counters and asks for no export. A
    /// counter that moved, a pending save, and each `STATE_IDLE_POLLS` idle
    /// polls give a complete poll.
    #[test]
    fn the_resident_exports_only_after_a_counter_moves() {
        let script = state_script();
        let start = at(&script, ":watch");
        let idle = watch_idle("watch");
        assert_eq!(script[start..start + idle.len()], idle);
        assert_eq!(idle[1], "mpause pausems");
        assert!(script[..start].contains(&format!("pausems = {STATE_POLL_MS}")));
        assert_eq!(
            idle[6],
            format!(
                "hint = registry[{}] + registry[{}] + registry[{}]",
                HOST_STATE_CHANGES / 4,
                HOST_RECIPE_CHANGES / 4,
                HOST_DIAL_SET_CHANGES / 4
            )
        );
        assert_eq!(
            idle[7..13],
            [
                format!("if hint <> quiet idle = {STATE_IDLE_POLLS}"),
                "idle = idle + 1".to_string(),
                format!("pausems = {STATE_IDLE_POLL_MS}"),
                format!("if svc <> 0 pausems = {STATE_POLL_MS}"),
                format!("if idle <= {STATE_IDLE_POLLS} goto watch"),
                format!("pausems = {STATE_POLL_MS}"),
            ]
        );
        // After the service start and the update poll, the idle loop has no
        // call, no export word, and no file command.
        assert_eq!(idle[2..6], services_poll());
        assert!(!idle[6..13].iter().any(|line| line.contains("call ")
            || line.contains("modulecode[")
            || line.contains("file")));
        // A complete poll starts as not quiet, and the first poll is complete.
        assert_eq!(idle[idle.len() - 1], "quiet = hint - 1");
        assert!(script[..start].contains(&"quiet = 0 - 1".into()));
        assert!(script[..start].contains(&"hint = 0".into()));
        assert!(script[..start].contains(&"idle = 0".into()));
        // Only a poll with an export and no pending save ends quiet.
        for name in ["watch", "profile_poll"] {
            let poll = watch_poll(name);
            let quiet = at(&poll, "quiet = hint");
            assert_eq!(poll[quiet + 1], format!("goto {name}"));
            assert_eq!(quiet + 2, poll.len());
            assert_eq!(
                poll[quiet - 4..quiet],
                [
                    format!("if captured = 0 goto {name}"),
                    format!("if changes <> saved goto {name}"),
                    format!("if rchanges <> rsaved goto {name}"),
                    format!("if dchanges <> dsaved goto {name}"),
                ]
            );
            assert!(at(&poll, "call release_capture") < quiet - 4);
        }
    }

    /// A timed-out request remains outstanding. A completed request is held
    /// through the final write, and malformed counts release without saving.
    #[test]
    fn the_resident_keeps_the_export_leased_through_io() {
        let capture = persist_capture();
        let request = at(
            &capture,
            &format!("{} = ticket", persist_word(PERSIST_REQUEST)),
        );
        assert!(at(&capture, "if ticket <> released goto capture_wait") < request);
        assert!(request < at(&capture, ":capture_wait"));
        assert!(at(&capture, "if attempts >= 5 return") < at(&capture, ":capture_ready"));
        let release = at(
            &capture,
            &format!("{} = ticket", persist_word(PERSIST_RELEASE)),
        );
        assert!(at(&capture, ":capture_invalid") < release);
        assert_eq!(capture[at(&capture, ":capture_ready") + 1], "mpause 1");
        assert_eq!(capture[release - 1], "mpause 1");
        let script = state_script();
        let save = &script[at(&script, ":save_state")..at(&script, ":save_state_end")];
        assert!(!save.iter().any(|line| line.contains("registry[")
            || line.contains(&format!("{} =", persist_word(PERSIST_RELEASE)))));
        let snapshot = &script[at(&script, ":snapshot")..at(&script, ":capture")];
        assert!(!snapshot.iter().any(|line| line.contains("registry[")));
        assert_eq!(
            snapshot
                .iter()
                .filter(|line| line.contains("modulecode["))
                .count(),
            capabilities::state_keys().len()
        );
    }

    /// The services-free installation keeps its original counter baseline
    /// and never accesses a nonexistent module array or waits for App export.
    #[test]
    fn module_free_installs_keep_the_legacy_state_path() {
        let script = state_script();
        let start = at(&script, "legacy = 0");
        let enabled = at(&script, "legacy = 1");
        assert!(start < enabled);
        assert!(script[start..enabled].contains(&"if modulewords <> 0 goto resident_export".into()));
        assert!(script[start..enabled].contains(&"if export <> 0 goto resident_export".into()));
        let baseline = at(
            &script,
            &format!(
                "if legacy <> 0 changes = registry[{}]",
                HOST_STATE_CHANGES / 4
            ),
        );
        assert!(baseline < at(&script, "saved = changes"));
        let capture = persist_capture();
        assert_eq!(capture[2], "if legacy <> 0 goto legacy_capture");
        let legacy = legacy_capture();
        assert!(!legacy.iter().any(|line| line.contains("modulecode[")));
        assert!(legacy.contains(&"mcount = 0".into()));
        assert!(legacy.contains(&format!("if pcount > {MAX_COUNT} pcount = 0")));
        let poll = watch_poll("watch");
        let release = at(&poll, "call release_capture");
        assert_eq!(poll[release - 1], "if legacy <> 0 goto watch_state_saved");
    }

    fn at(script: &[String], line: &str) -> usize {
        script
            .iter()
            .position(|l| l == line)
            .unwrap_or_else(|| panic!("{line}"))
    }

    /// The state files are in the data folder, which holds the loader. Without
    /// the folder, no save writes. The one other write renames the journal of
    /// a confirmed update over Wi-Fi in the package folder (`update_script`).
    #[test]
    fn the_loader_saves_in_the_data_folder() {
        let script = state_script();
        let check = at(&script, "if result = 0 stateok = 0");
        assert_eq!(script[check - 1], "foldersearch 'C:\\GRKU'");
        assert!(check < at(&script, ":watch"));
        for file in StateFile::ALL {
            let save = at(&script, &format!(":save_{}", label(file)));
            assert_eq!(
                script[save + 1],
                format!("if stateok = 0 goto save_{}_end", label(file))
            );
        }
        let update = "filerename 'C:\\SCRIPT\\GRKU\\COMMIT.REQ' 'C:\\SCRIPT\\GRKU\\COMMIT.TTL'";
        assert_eq!(script.iter().filter(|l| *l == update).count(), 1);
        let writes: Vec<_> = script
            .iter()
            .filter(|l| l.starts_with("filecreate") || l.starts_with("filerename"))
            .filter(|l| *l != update)
            .collect();
        // Each save: the TMP of a cut save goes to TXT, the TMP, its rename.
        assert_eq!(writes.len(), 3 * StateFile::ALL.len());
        assert!(
            writes.iter().all(|l| l.contains("C:\\GRKU\\")),
            "{writes:?}"
        );
    }

    /// A start that stops leaves its step in INSTALL.ERR: the loader writes
    /// the status of each step before its first request, keeps the status
    /// of a failed SCAN or INSTALL, and removes the file after the install.
    #[test]
    fn the_loader_leaves_the_status_of_each_step() {
        let script = loader();
        let script = String::from_utf8_lossy(&script);
        let lines: Vec<_> = script.lines().collect();
        let at = |line: &str| {
            lines
                .iter()
                .position(|l| *l == line)
                .unwrap_or_else(|| panic!("{line}"))
        };
        let after = |from: usize, line: &str| {
            from + lines[from..]
                .iter()
                .position(|l| *l == line)
                .unwrap_or_else(|| panic!("{line}"))
        };
        // No step deletes the status of the last start before it writes its own.
        let first = at("call write_error");
        assert!(lines[..first].iter().all(|l| !l.contains("INSTALL.ERR")));
        assert_eq!(lines[first - 1], "failure = 60");
        assert!(first < at(":scan"));
        let install = at(":install");
        assert_eq!(lines[install - 5], "failure = 62");
        assert_eq!(lines[install - 4], "call write_error");
        assert_eq!(lines[install - 3], "mb[13] = 1");
        assert!(at("failure = 61") > at(":plan_box"));
        // A status of INSTALL stops the loader; its own status waits.
        let read = after(install, "call read_error");
        assert_eq!(lines[read + 1], "if errorstatus = 62 goto install_wait");
        assert_eq!(lines[read + 2], "if errorstatus != 0 goto reject");
        let installed = at(":installed");
        assert_eq!(
            lines[installed + 1],
            "filedelete 'C:\\SCRIPT\\GRKU\\INSTALL.ERR'"
        );
        // A stop writes the status of the step only over a status of the
        // loader, or without a file.
        let reject = at(":reject");
        assert_eq!(
            &lines[reject + 1..reject + 9],
            [
                "call read_error",
                "if errorstatus = 0 goto reject_write",
                "if errorstatus = 60 goto reject_write",
                "if errorstatus = 62 goto reject_write",
                "goto reject_end",
                ":reject_write",
                "call write_error",
                ":reject_end",
            ]
        );
        // The status file is read byte by byte: a filereadln of a last line
        // without a newline blocks the interpreter.
        assert!(!script.contains("filereadln"));
    }

    /// The loader and the one-shot start of the core meet in the mailbox,
    /// the second script array (`abi::MAILBOX_FIELDS`): the loader clears the
    /// words that it reads, sends SCAN.SH until the start says that it runs,
    /// takes the plan header from the mailbox or from the card, posts that
    /// the arrays exist after its last allocation, and waits for the result
    /// in the mailbox or on the card. INSTALL.SH is sent only as the watchdog.
    #[test]
    fn the_loader_meets_the_start_in_the_mailbox() {
        let script = loader();
        let script = String::from_utf8_lossy(&script);
        let lines: Vec<_> = script.lines().collect();
        let at = |line: &str| {
            lines
                .iter()
                .position(|l| *l == line)
                .unwrap_or_else(|| panic!("{line}"))
        };
        assert_eq!(lines[at("intdim ba 256") + 1], "intdim mb 16");
        for word in [0, 10, 11, 12, 13] {
            assert!(at(&format!("mb[{word}] = 0")) < at("mpause 2000"));
        }
        let scan = at(":scan");
        assert_eq!(lines[scan + 1], "if started <> 0 goto scan_posted");
        assert_eq!(
            lines[scan + 2],
            "sendln 'lcmd sh /media/storage1/SCRIPT/GRKU/SCAN.SH'"
        );
        assert_eq!(lines[scan + 3], "started = mb[12]");
        assert_eq!(lines[at(":scan_posted") + 1], "posted = mb[0]");
        assert_eq!(
            lines[at(":scan_posted") + 2],
            format!("if posted = {} goto plan_box", crate::abi::PLAN_MAGIC_VALUE)
        );
        assert!(at("if posted = 2 goto start_failed") < at(":plan_box"));
        // The plan header from the mailbox, in the order of the plan fields.
        let plan_box = at(":plan_box");
        assert_eq!(
            &lines[plan_box + 2..plan_box + 8],
            [
                "count = mb[1]",
                "words = mb[2]",
                "chunks = mb[3]",
                "modulewords = mb[5]",
                "moduletiles = mb[6]",
                "goto plan_check",
            ]
        );
        assert!(at(":plan_file") < at(":plan_check"));
        assert!(at(&format!("intdim tailarea {TAIL_WORDS}")) < at("mb[13] = 1"));
        assert!(at("mb[13] = 1") < at(":install"));
        // The result: the mailbox first, then the file.
        let install = at(":install");
        assert_eq!(lines[install + 1], "posted = mb[10]");
        assert_eq!(lines[install + 2], "if posted = 1 goto installed");
        assert_eq!(lines[install + 3], "if posted = 2 goto start_failed");
        assert_eq!(
            lines[install + 4],
            "filesearch 'C:\\SCRIPT\\GRKU\\INSTALL.OK'"
        );
        // INSTALL.SH only after each 10 s without a result.
        let watchdog = at("watchdog = attempts % 100");
        assert_eq!(
            lines[watchdog + 1],
            "if watchdog = 0 sendln 'lcmd sh /media/storage1/SCRIPT/GRKU/INSTALL.SH'"
        );
        assert_eq!(
            script
                .matches("lcmd sh /media/storage1/SCRIPT/GRKU/INSTALL.SH")
                .count(),
            1
        );
        // A failure of the start leaves its status in INSTALL.ERR.
        let failed = at(":start_failed");
        assert_eq!(lines[failed + 1], "failure = mb[11]");
        assert_eq!(lines[failed + 4], "call write_error");
    }

    /// INSTALL restores the state before the hooks start (runtime/state.h),
    /// so the loader only writes the file. Its start is the restored values.
    #[test]
    fn the_loader_reads_no_state_file() {
        let script = loader();
        let script = String::from_utf8_lossy(&script);
        let opens: Vec<_> = script
            .lines()
            .filter(|l| l.starts_with("fileopen"))
            .collect();
        // The plan, the status of INSTALL.ERR, and the profile file, which
        // the loader appends to.
        assert!(
            opens.iter().all(|l| l.contains("PLAN.BIN")
                || l.ends_with("INSTALL.ERR' 0")
                || l.ends_with("PROFILE.LOG' 1")),
            "{opens:?}"
        );
        assert!(!script.contains("SCRIPT\\PLUGINS"));
        let state = state_script();
        let start = at(&state, "saved = changes");
        assert!(start < at(&state, ":watch"));
    }

    /// INSTALL restores the state of GRKit 1.2 when the data folder has no
    /// state file, so the loader then saves at the first poll.
    #[test]
    fn the_loader_saves_at_once_without_a_state_file() {
        let state = state_script();
        let force = at(&state, "if result = 0 saved = changes - 1");
        assert_eq!(state[force - 1], "filesearch 'C:\\GRKU\\STATE.TXT'");
        assert!(at(&state, "saved = changes") < force);
        assert!(force < at(&state, ":watch"));
    }

    /// A core key with value 0 has no entry, because a missing core key restores 0.
    #[test]
    fn the_loader_writes_only_keys_with_a_value() {
        let script = state_script();
        for (i, key) in capabilities::state_keys().iter().enumerate() {
            let write = at(
                &script,
                &format!("filewriteln sfh '{}'", state_key_id(&key.name)),
            );
            assert_eq!(
                script[write - 1],
                format!("if value{i} = 0 goto save_key{i}")
            );
            assert_eq!(script[write + 3], format!(":save_key{i}"));
        }
    }
    /// Module settings must persist zero even when their default is nonzero.
    #[test]
    fn the_loader_saves_module_zero() {
        let script = state_script();
        let start = at(&script, ":save_modules");
        let end = at(&script, ":save_modules_next");
        let lines = &script[start..end];
        assert!(lines.contains(&"if mid <= 0 goto save_modules_next".to_owned()));
        assert!(lines.contains(&"if mvalue < 0 goto save_modules_next".to_owned()));
        assert!(!lines.contains(&"if mvalue <= 0 goto save_modules_next".to_owned()));
        assert!(lines.contains(&"int2str line mvalue".to_owned()));
    }

    /// The official firmware has another command under the name of the
    /// fast-boot loader, so the loader sends it only after the probe found
    /// the fast-boot loader and its file is on the card. A first array comes
    /// before the planned arrays, with or without fast-boot files.
    #[test]
    fn the_loader_runs_code_from_the_card_only_after_the_probe() {
        use crate::camera::GR3;
        let releases = ["2.10", "2.20"].map(|firmware| FastRelease::new(&GR3, firmware).unwrap());
        let script = String::from_utf8(loader_with(ICON_STRIDE, &releases)).unwrap();
        let lines: Vec<_> = script.lines().collect();
        let at = |line: &str| {
            lines
                .iter()
                .position(|l| *l == line)
                .unwrap_or_else(|| panic!("{line}"))
        };
        let first_array = lines.iter().position(|l| l.starts_with("intdim ")).unwrap();
        assert_eq!(lines[first_array], "intdim ba 256");
        let probe = at("sendln 'SYS_buildinfo 0'");
        assert!(first_array < probe);
        // The probe words are 0 before the probe, so stale memory never
        // passes it on the official firmware.
        assert_eq!(lines[probe - 2..probe], ["ba[0] = 0", "ba[1] = 0"]);
        assert_eq!(
            lines[probe + 1..probe + 7],
            [
                "if ba[0] <> 1129202771 goto probed",
                "fastreason = 2",
                "fastinterface = ba[1]",
                "if ba[1] <> 1 goto probed",
                "fastreason = 3",
                "release = ba[2] * 1000 + ba[3]",
            ]
        );
        let probed = at(":probed");
        // Only the probe sets a release, and only with its file on the card.
        for (index, line) in lines.iter().enumerate() {
            if line.contains("fast = ")
                && !line.ends_with("fast = 0")
                && !line.starts_with("if fast")
            {
                assert!(probe < index && index < probed, "{line}");
                assert!(lines[index - 1].starts_with("filesearch "), "{line}");
            }
        }
        for (index, release) in releases.iter().enumerate() {
            let number = release.number();
            let path = release.rtos_path();
            let install = release.install_rtos_path();
            // Both files of the release must be on the card.
            let set = at(&format!("if result <> 0 fast = {number}"));
            assert_eq!(
                lines[set - 5..set],
                [
                    format!("if release <> {number} goto probe{}", index + 1),
                    "fastreason = 4".into(),
                    format!("filesearch '{path}'"),
                    format!("if result = 0 goto probe{}", index + 1),
                    format!("filesearch '{install}'"),
                ]
            );
            at(&format!(
                "if fast = {number} sendln 'SYS_memovr {path} 0 call'"
            ));
            assert!(
                at(":install")
                    < at(&format!(
                        "if fast = {number} sendln 'SYS_memovr {install} 0 call'"
                    ))
            );
        }
        for line in lines.iter().filter(|l| l.contains("SYS_memovr")) {
            assert!(line.starts_with("if fast "), "{line}");
        }
        // The status word is "not read" before the fast-boot file runs.
        let scan = at("if fast = 0 goto linux");
        assert_eq!(lines[scan + 1], "ba[254] = 999");
        assert_eq!(lines[scan + 2 + releases.len()], "faststatus = ba[254]");
        // A fast-boot SCAN without a plan notes its status and falls back to
        // Linux.
        let linux = at(":linux");
        assert_eq!(
            &lines[linux - 4..linux + 4],
            [
                "if result != 0 goto plan_file",
                "fastreason = 5",
                "call fast_log",
                "fast = 0",
                ":linux",
                "mpause 2000",
                "sendln 'lcmd_resp on'",
                "started = 0",
            ]
        );
        assert!(at("if fast = 0 goto linux") < linux);
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("if fast = ") && l.contains("SYS_memovr")),
            "the install file runs at each request"
        );
        // On the fast-boot firmware, the install file installs at each
        // request, and the loader sends no INSTALL.SH.
        assert_eq!(
            lines[at("watchdog = attempts % 100") - 1],
            "if fast <> 0 goto install_next"
        );

        // Without fast-boot files, the loader asks for no probe and runs no
        // code from the card.
        let plain = String::from_utf8(loader()).unwrap();
        assert!(!plain.contains("SYS_buildinfo"));
        assert!(plain.contains("\r\nintdim ba 256\r\nintdim mb 16\r\n"));
        assert!(plain.contains("\r\nmb[13] = 0\r\nfast = 0\r\n"));
        assert!(!plain
            .lines()
            .any(|l| l.contains("SYS_memovr") && !l.starts_with("if fast <> 0")));
        assert!(!plain.contains("allocated"));
        assert!(plain.contains("\r\nif errorstatus != 0 goto reject\r\n"));
    }

    /// A failed fast-boot INSTALL runs SCAN and INSTALL through Linux. The
    /// planned arrays exist then, so the second plan must have their sizes,
    /// and the loader does not allocate them again.
    #[test]
    fn a_failed_fast_install_falls_back_to_linux_with_the_same_arrays() {
        use crate::camera::GR4;
        let releases = [FastRelease::new(&GR4, "1.20").unwrap()];
        let script = String::from_utf8(loader_with(ICON_STRIDE, &releases)).unwrap();
        let lines: Vec<_> = script.lines().collect();
        let at = |line: &str| {
            lines
                .iter()
                .position(|l| *l == line)
                .unwrap_or_else(|| panic!("{line}"))
        };
        assert!(at("allocated = 0") < at(":linux"));
        // The arrays are allocated once.
        let check = at("if allocated <> 0 goto check_arrays");
        assert_eq!(lines[check + 1], "intdim registry words");
        let tail = at(&format!("intdim tailarea {TAIL_WORDS}"));
        assert_eq!(lines[tail + 1], format!("intdim textarea {TEXT_WORDS}"));
        let tail = tail + 1;
        assert_eq!(
            lines[tail + 1..tail + 15],
            [
                "allocated = 1",
                "hadcount = count",
                "hadwords = words",
                "hadchunks = chunks",
                "hadmodwords = modulewords",
                "hadmodtiles = moduletiles",
                "goto arrays_ready",
                ":check_arrays",
                "if count <> hadcount goto reject",
                "if words <> hadwords goto reject",
                "if chunks <> hadchunks goto reject",
                "if modulewords <> hadmodwords goto reject",
                "if moduletiles <> hadmodtiles goto reject",
                ":arrays_ready",
            ]
        );
        assert_eq!(
            lines
                .iter()
                .filter(|l| l.starts_with("intdim registry"))
                .count(),
            1
        );
        // An install file that did not run INSTALL, or a failure status of
        // INSTALL, goes to the fallback. It notes the status, removes the
        // results of the fast-boot steps, and runs SCAN.SH.
        // The install file runs at each request; the one-shot start installs
        // through Linux, so the loader sends no INSTALL.SH there.
        let install = at(":install");
        let send = install
            + lines[install..]
                .iter()
                .position(|l| l.starts_with("if fast = ") && l.contains("SYS_memovr"))
                .unwrap();
        assert_eq!(
            lines[send + 1..send + 4],
            [
                "faststatus = ba[254]",
                "if fast = 0 faststatus = 0",
                "if faststatus >= 998 goto install_not_run",
            ]
        );
        assert_eq!(lines[at(":install") + 1], "ba[254] = 999");
        at("if errorstatus != 0 goto install_failed");
        let not_run = at(":install_not_run");
        assert_eq!(
            lines[not_run..not_run + 17],
            [
                ":install_not_run",
                "errorstatus = faststatus",
                ":install_failed",
                "if fast = 0 goto reject",
                "if errorstatus = 24 goto reject",
                "faststatus = errorstatus",
                "fastreason = 6",
                "call fast_log",
                "fast = 0",
                "filedelete 'C:\\SCRIPT\\GRKU\\PLAN.BIN'",
                "filedelete 'C:\\SCRIPT\\GRKU\\PLAN.TMP'",
                "filedelete 'C:\\SCRIPT\\GRKU\\INSTALL.LCK'",
                "attempts = 0",
                "failure = 60",
                "call write_error",
                "goto linux",
                ":reject_close",
            ]
        );
        // The fallback is reachable only through its labels.
        assert_eq!(lines[not_run - 1], "goto reject");
    }

    /// The camera's script interpreter reads a whole file when it includes
    /// it, and a file that is too large stops the start with "mem error"
    /// before its first line: GRKU 1.8.2 shipped a loader of 36,533 bytes,
    /// which a GR IV 1.11 refused, where the 35,916 bytes of 1.7.0 ran. So
    /// the loader holds only the steps up to INSTALL, the resident part is
    /// its own file, and each stays far below the size that failed. A change
    /// that crosses a bound must move code out of that file, not raise it.
    /// The resident bound went from 30 to 32 KB once, for GRKit's save of a
    /// lone TMP file after a power loss (d3480f2c): 32 KB is still below the
    /// 35,916 bytes that ran.
    #[test]
    fn the_scripts_stay_far_below_the_size_that_stopped_a_camera() {
        const FAILED: usize = 36_533;
        const LOADER_MAX: usize = 16 * 1024;
        const RESIDENT_MAX: usize = 32 * 1024;
        let releases: Vec<_> = ["1.11", "1.20", "1.21"]
            .iter()
            .map(|firmware| FastRelease::new(&crate::camera::GR4, firmware).unwrap())
            .collect();
        for loader in [loader(), loader_with(ICON_STRIDE, &releases)] {
            assert!(
                loader.len() <= LOADER_MAX,
                "LOADER.TTL has {} bytes",
                loader.len()
            );
        }
        let resident = resident();
        assert!(
            resident.len() <= RESIDENT_MAX,
            "RESIDENT.TTL has {} bytes",
            resident.len()
        );
        const { assert!(RESIDENT_MAX < FAILED && LOADER_MAX < FAILED) };
        // The resident part jumps only to its own labels, and the loader only
        // to its own: an include does not share labels across the files.
        let labels = |script: &str| -> Vec<String> {
            script
                .split("\r\n")
                .filter_map(|line| line.strip_prefix(':').map(str::to_owned))
                .collect()
        };
        let targets = |script: &str| -> Vec<String> {
            script
                .split("\r\n")
                .flat_map(|line| {
                    // The words outside quoted text: a quoted command such as
                    // `SYS_memovr ... call` is not a jump.
                    let bare: String = line.split('\'').step_by(2).collect::<Vec<_>>().join(" ");
                    let words: Vec<&str> = bare.split_whitespace().collect();
                    words
                        .windows(2)
                        .filter(|pair| pair[0] == "goto" || pair[0] == "call")
                        .map(|pair| pair[1].to_owned())
                        .collect::<Vec<_>>()
                })
                .collect()
        };
        // With the Wi-Fi service (a test build, `WIFI_SERVICE`), the
        // resident part is larger and stays below the 35,916 bytes that ran.
        let with_wifi = resident_with(true);
        assert!(
            with_wifi.len() < 35_916,
            "RESIDENT.TTL with the Wi-Fi service has {} bytes",
            with_wifi.len()
        );
        for script in [
            String::from_utf8(loader_with(ICON_STRIDE, &releases)).unwrap(),
            String::from_utf8(resident).unwrap(),
            String::from_utf8(with_wifi).unwrap(),
        ] {
            let own = labels(&script);
            for target in targets(&script) {
                assert!(own.contains(&target), "{target} is not a label of its file");
            }
        }
    }

    /// GRKU ships the Wi-Fi service off: the resident part neither starts
    /// the service nor looks for an update over Wi-Fi, and the parts that
    /// stay are those of a build with the service.
    #[test]
    fn the_resident_part_has_no_wifi_service_while_it_is_off() {
        const { assert!(!WIFI_SERVICE) };
        let off = String::from_utf8(resident()).unwrap();
        let on = String::from_utf8(resident_with(true)).unwrap();
        for text in [
            "SCAN.SH serve",
            "SCAN.SH stop",
            "SERVE.BIN",
            "COMMIT.REQ",
            "COMMIT.VER",
            "hasserve",
            "update_poll",
            "lcmd_resp on",
        ] {
            assert!(!off.contains(text), "{text}");
            assert!(on.contains(text), "{text}");
        }
        let on_lines: Vec<&str> = on.split("\r\n").collect();
        let mut at = 0;
        for line in off.split("\r\n") {
            at += on_lines[at..]
                .iter()
                .position(|known| *known == line)
                .unwrap()
                + 1;
        }
    }

    /// A start that does not use its fast-boot files, or stops using them,
    /// writes the reason to the boot log, which a person sends with a
    /// report. A start that installs through them writes nothing there.
    #[test]
    fn a_start_without_the_fast_boot_files_notes_why_in_the_boot_log() {
        use crate::camera::GR4;
        let releases = [FastRelease::new(&GR4, "1.20").unwrap()];
        let script = String::from_utf8(loader_with(ICON_STRIDE, &releases)).unwrap();
        let lines: Vec<_> = script.lines().collect();
        let at = |line: &str| {
            lines
                .iter()
                .position(|l| *l == line)
                .unwrap_or_else(|| panic!("{line}"))
        };
        // Three calls: after the probe, after SCAN, after INSTALL. Each sets
        // the reason first, and each but the first ends the fast-boot steps.
        let calls: Vec<_> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.contains("call fast_log"))
            .map(|(index, _)| index)
            .collect();
        assert_eq!(calls.len(), 3);
        assert_eq!(lines[calls[0]], "if fast = 0 call fast_log");
        assert_eq!(lines[calls[0] - 1], ":probed");
        for &call in &calls[1..] {
            assert_eq!(lines[call], "call fast_log");
            assert!(lines[call - 1].starts_with("fastreason = "));
            assert_eq!(lines[call + 1], "fast = 0");
        }
        // The subroutine appends one line to GRKU/BOOT.TXT.
        let log = at(":fast_log");
        assert!(log > at("end"));
        for line in [
            "fileopen lfh 'C:\\GRKU\\BOOT.TXT' 1",
            "filecreate lfh 'C:\\GRKU\\BOOT.TXT'",
            "if result = 0 foldercreate 'C:\\GRKU'",
            "filewrite lfh 'fast-boot'",
            "if fastreason = 1 filewrite lfh ' off: official firmware'",
            "if fastreason = 4 filewrite lfh ' off: files missing'",
            "if fastreason = 6 filewrite lfh ' install '",
            "if fastreason >= 5 filewrite lfh ', Linux used'",
            "filewriteln lfh ''",
            "fileclose lfh",
        ] {
            assert!(lines[log..].contains(&line), "{line}");
        }
        assert_eq!(lines.last(), Some(&"return"));
        // Without fast-boot files, the loader has no reason to note.
        let plain = String::from_utf8(loader()).unwrap();
        assert!(!plain.contains("fast_log"));
        assert!(!plain.contains("fastreason"));
    }
}
