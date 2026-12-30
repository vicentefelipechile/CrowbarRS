use crate::reader::{crc32, Reader};
use anyhow::{bail, Result};
use std::collections::{BTreeMap, HashMap};
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Detailed result of unpacking one or more packages.
#[derive(Debug, Clone, Default)]
pub struct UnpackReport {
    pub packages: usize,
    pub files: usize,
    pub bytes: u64,
    /// (relative path inside the package, size in bytes)
    pub entries: Vec<(String, u64)>,
    pub errors: Vec<String>,
    /// (package path, files extracted, bytes extracted)
    pub package_runs: Vec<(String, usize, u64)>,
}

impl UnpackReport {
    fn add_entry(&mut self, rel: &str, bytes: u64) {
        self.entries.push((rel.to_string(), bytes));
        self.files += 1;
        self.bytes += bytes;
    }

    fn merge(&mut self, other: UnpackReport) {
        self.packages += other.packages;
        self.files += other.files;
        self.bytes += other.bytes;
        self.entries.extend(other.entries);
        self.errors.extend(other.errors);
        self.package_runs.extend(other.package_runs);
    }
}

/// Number of worker threads used for CPU/IO parallel folder operations.
pub fn unpack_worker_count() -> usize {
    std::thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(1)
        .max(1)
}

/// Run `f(0..n)` across a small worker pool, preserving input order.
pub(crate) fn parallel_for<T, F>(n: usize, f: F) -> Vec<T>
where
    T: Send,
    F: Fn(usize) -> T + Sync,
{
    if n == 0 {
        return Vec::new();
    }
    let threads = unpack_worker_count().min(n).max(1);
    if threads <= 1 {
        return (0..n).map(f).collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let tx = tx.clone();
            let next = &next;
            let f = &f;
            scope.spawn(move || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= n {
                    break;
                }
                if tx.send((i, f(i))).is_err() {
                    break;
                }
            });
        }
    });
    drop(tx);
    let mut slots: Vec<Option<T>> = (0..n).map(|_| None).collect();
    for (i, value) in rx {
        slots[i] = Some(value);
    }
    slots
        .into_iter()
        .map(|s| s.expect("parallel_for worker result missing"))
        .collect()
}

/// Package unpack options matching Crowbar++ AppSettings:
/// UnpackFolderForEachPackageIsChecked (unpack into a subfolder named
/// after the package), UnpackKeepFullPathIsChecked (keep full package
/// path instead of stripping the selected relative path) and
/// UnpackLogFileIsChecked (write `unpack-log.txt` in the output folder).
#[derive(Debug, Clone, Default)]
pub struct UnpackOptions {
    pub folder_per_package: bool,
    pub keep_full_path: bool,
    pub selected_relative_path: String,
    pub log_file: bool,
    /// Internal: append to an existing unpack-log.txt instead of
    /// truncating it (used when unpacking many packages in folder mode).
    pub append_log: bool,
}

fn package_stem(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "package".to_string())
}

fn strip_selected_prefix(rel: &str, selected: &str) -> String {
    let rel_c = rel.replace('\\', "/");
    let sel_c = selected.replace('\\', "/");
    let sel = sel_c.trim_matches('/');
    if sel.is_empty() {
        return rel_c;
    }
    let rel_parts: Vec<&str> = rel_c.split('/').filter(|s| !s.is_empty()).collect();
    let sel_parts: Vec<&str> = sel.split('/').filter(|s| !s.is_empty()).collect();
    if rel_parts.len() <= sel_parts.len() {
        return rel_c;
    }
    let matches = sel_parts.iter().enumerate().all(|(i, s)| {
        rel_parts
            .get(i)
            .map(|r| r.eq_ignore_ascii_case(s))
            .unwrap_or(false)
    });
    if matches {
        rel_parts[sel_parts.len()..].join("/")
    } else {
        rel_c
    }
}

/// Destination path for one package entry after applying UnpackOptions.
fn package_dest_path(
    input_file: &Path,
    out_dir: &Path,
    rel: &str,
    opts: &UnpackOptions,
) -> PathBuf {
    let base = if opts.folder_per_package {
        out_dir.join(package_stem(input_file))
    } else {
        out_dir.to_path_buf()
    };
    let rel = if !opts.keep_full_path && !opts.selected_relative_path.trim().is_empty() {
        strip_selected_prefix(rel, &opts.selected_relative_path)
    } else {
        rel.replace('\\', "/")
    };
    base.join(rel.replace('\\', "/"))
}

fn init_unpack_log(out_dir: &Path, input: &Path, opts: &UnpackOptions) -> Result<()> {
    if opts.log_file {
        std::fs::create_dir_all(out_dir)?;
        let mut f = if opts.append_log {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(out_dir.join("unpack-log.txt"))?
        } else {
            std::fs::File::create(out_dir.join("unpack-log.txt"))?
        };
        writeln!(
            f,
            "Unpacking from \"{}\" to \"{}\" ...",
            input.display(),
            out_dir.display()
        )?;
    }
    Ok(())
}

fn append_unpack_log(out_dir: &Path, line: &str, opts: &UnpackOptions) {
    if opts.log_file {
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out_dir.join("unpack-log.txt"))
        {
            let _ = writeln!(f, "{}", line);
        }
    }
}

// ---------------- GMA (GMAD) ----------------
// Layout per decompiled Crowbar++ GmaFile: "GMAD", version u8,
// steamID[8], timestamp[8], requiredContent cstr, name cstr,
// description cstr, author cstr, addonVersion u32, then entries
// (fileNumber u32, path cstr, size i64, crc u32) ended by 0, then raw data.

pub fn gma_unpack(gma_path: &Path, out_dir: &Path) -> Result<usize> {
    gma_unpack_opts(gma_path, out_dir, &UnpackOptions::default()).map(|r| r.files)
}

fn gma_unpack_opts(
    gma_path: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    let data = std::fs::read(gma_path)?;
    let mut r = Reader::new(&data);
    let id = String::from_utf8_lossy(r.bytes(4)?).into_owned();
    if id != "GMAD" {
        bail!("not a GMA file (magic {:?})", id);
    }
    let _version = r.u8()?;
    r.bytes(8)?; // steam id
    r.bytes(8)?; // timestamp
    let _required = r.cstr();
    let _name = r.cstr();
    let _desc = r.cstr();
    let _author = r.cstr();
    let _addon_version = r.u32()?;
    let mut entries: Vec<(String, u64)> = Vec::new();
    loop {
        let num = r.u32()?;
        if num == 0 {
            break;
        }
        let path = r.cstr();
        let size = r.i64()? as u64;
        let _crc = r.u32()?;
        entries.push((path, size));
    }
    // Resolve every payload slice first, then write files across all cores.
    let mut jobs: Vec<(String, PathBuf, usize, usize)> = Vec::with_capacity(entries.len());
    let mut cursor = r.pos;
    for (path, size) in entries {
        let start = cursor;
        let end = start
            .checked_add(size as usize)
            .ok_or_else(|| anyhow::anyhow!("GMA entry size overflow"))?;
        if end > data.len() {
            bail!("unexpected end of GMA data while reading {}", path);
        }
        cursor = end;
        let out_path = package_dest_path(gma_path, out_dir, &path, opts);
        jobs.push((path, out_path, start, end));
    }
    std::fs::create_dir_all(out_dir)?;
    init_unpack_log(out_dir, gma_path, opts)?;
    let data_ref: &[u8] = &data;
    let written = parallel_for(jobs.len(), |i| {
        let (rel, out_path, start, end) = &jobs[i];
        if let Some(parent) = out_path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                return Err(format!("{}: {}", rel, e));
            }
        }
        match std::fs::write(out_path, &data_ref[*start..*end]) {
            Ok(()) => Ok(()),
            Err(e) => Err(format!("{}: {}", rel, e)),
        }
    });
    let mut report = UnpackReport {
        packages: 1,
        ..Default::default()
    };
    for (i, res) in written.into_iter().enumerate() {
        let (rel, _, start, end) = &jobs[i];
        match res {
            Ok(()) => {
                let norm = rel.replace('\\', "/");
                append_unpack_log(out_dir, &norm, opts);
                report.add_entry(&norm, (end - start) as u64);
            }
            Err(e) => report.errors.push(e),
        }
    }
    Ok(report)
}

pub fn gma_pack(folder: &Path, out_path: &Path) -> Result<usize> {
    let mut files: Vec<PathBuf> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, out)?;
            } else {
                out.push(p);
            }
        }
        Ok(())
    }
    walk(folder, &mut files)?;
    files.sort();
    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"GMAD");
    buf.push(3u8);
    buf.extend_from_slice(&[0u8; 8]); // steam id
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    buf.extend_from_slice(&ts.to_le_bytes());
    // gmad uses the addon.json title as the GMA name when present.
    let addon_json_path = folder.join("addon.json");
    let addon_info = if addon_json_path.is_file() {
        crate::tools::read_addon_json(&addon_json_path).ok()
    } else {
        None
    };
    let name = addon_info
        .as_ref()
        .map(|i| i.title.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| {
            folder
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "addon".to_string())
        });
    let description = addon_info
        .as_ref()
        .map(|i| i.description.clone())
        .unwrap_or_default();
    let author = addon_info
        .as_ref()
        .map(|i| i.author.clone())
        .unwrap_or_default();
    for s in ["", name.as_str(), description.as_str(), author.as_str()] {
        buf.extend_from_slice(s.as_bytes());
        buf.push(0);
    }
    buf.extend_from_slice(&1u32.to_le_bytes()); // addon version
    let mut payloads: Vec<Vec<u8>> = Vec::new();
    for (i, f) in files.iter().enumerate() {
        let rel = f
            .strip_prefix(folder)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = std::fs::read(f)?;
        buf.extend_from_slice(&((i as u32) + 1).to_le_bytes());
        buf.extend_from_slice(rel.as_bytes());
        buf.push(0);
        buf.extend_from_slice(&(bytes.len() as i64).to_le_bytes());
        buf.extend_from_slice(&crc32(&bytes).to_le_bytes());
        payloads.push(bytes);
    }
    buf.extend_from_slice(&0u32.to_le_bytes());
    for p in &payloads {
        buf.extend_from_slice(p);
    }
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::File::create(out_path)?.write_all(&buf)?;
    Ok(files.len())
}

/// Header metadata of a GMA (GMAD) package.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GmaMetadata {
    pub version: u8,
    pub timestamp: u64,
    pub required_content: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub addon_version: u32,
}

/// Read the GMA header metadata without extracting the package.
pub fn gma_read_metadata(gma_path: &Path) -> Result<GmaMetadata> {
    let data = std::fs::read(gma_path)?;
    let mut r = Reader::new(&data);
    let id = String::from_utf8_lossy(r.bytes(4)?).into_owned();
    if id != "GMAD" {
        bail!("not a GMA file (magic {:?})", id);
    }
    let version = r.u8()?;
    r.bytes(8)?; // steam id
    let timestamp = r.u64()?;
    let required_content = r.cstr();
    let name = r.cstr();
    let description = r.cstr();
    let author = r.cstr();
    let addon_version = r.u32()?;
    Ok(GmaMetadata {
        version,
        timestamp,
        required_content,
        name,
        description,
        author,
        addon_version,
    })
}

// ---------------- VPK (Valve) ----------------
// Layout per decompiled Crowbar++ VpkFile: signature u32, version,
// directoryLength (+ v2 extra fields), then tree of null-terminated
// extension/path/filename strings with (crc, preloadBytes u16,
// archiveIndex u16, offset u32, length u32, terminator u16) per file.

struct VpkEntry {
    ext: String,
    path: String,
    name: String,
    crc: u32,
    preload: Vec<u8>,
    archive_index: u16,
    offset: u32,
    length: u32,
}

const VPK_ID: u32 = 0x55AA_1234;
const FPX_ID: u32 = 872_366_386;

fn sibling_archive_path(dir_file: &Path, index: u16) -> PathBuf {
    let s = dir_file.to_string_lossy();
    let ext = dir_file
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_else(|| "vpk".to_string());
    for suffix in ["_dir.vpk", "_fdr.fpx", "_dir.fpx", "_fdr.vpk"] {
        if let Some(base) = s.rsplit_once(suffix) {
            return PathBuf::from(format!("{}_{:03}.{}", base.0, index, ext));
        }
    }
    let stem = dir_file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let base = s.strip_suffix(&format!(".{}", ext)).unwrap_or(&stem);
    PathBuf::from(format!("{}_{:03}.{}", base, index, ext))
}

pub fn vpk_unpack(vpk_path: &Path, out_dir: &Path) -> Result<usize> {
    vpk_unpack_opts(vpk_path, out_dir, &UnpackOptions::default()).map(|r| r.files)
}

/// Read one file from a Valve VPK (or FPX) directory file without
/// unpacking the whole archive. `rel_path` is e.g. "models/m_anm.mdl".
pub fn vpk_extract_entry(vpk_path: &Path, rel_path: &str) -> Result<Option<Vec<u8>>> {
    let data = std::fs::read(vpk_path)?;
    if data.len() < 12 {
        bail!("file too small");
    }
    let sig = u32::from_le_bytes(data[0..4].try_into().unwrap());
    if sig != VPK_ID && sig != FPX_ID {
        return Ok(None);
    }
    let mut r = Reader::new(&data);
    let _sig = r.u32()?;
    let version = r.u32()?;
    let dir_len = r.u32()? as usize;
    if version == 196610 {
        return Ok(None);
    }
    if version == 2 {
        let _ = r.u32()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
    }
    let data_base = r.pos + dir_len;
    let wanted = rel_path
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_lowercase();
    loop {
        let ext = r.cstr();
        if ext.is_empty() {
            break;
        }
        loop {
            let path = r.cstr();
            if path.is_empty() {
                break;
            }
            loop {
                let name = r.cstr();
                if name.is_empty() {
                    break;
                }
                let _crc = r.u32()?;
                let preload_count = r.u16()? as usize;
                let archive_index = r.u16()?;
                let offset = r.u32()?;
                let length = r.u32()?;
                let _term = r.u16()?;
                let preload = r.bytes(preload_count)?.to_vec();
                let rel = if path == " " {
                    format!("{}.{}", name, ext)
                } else {
                    format!("{}/{}.{}", path, name, ext)
                };
                if rel.to_lowercase() == wanted {
                    let mut content = preload;
                    if length > 0 {
                        let owned: Vec<u8> = if archive_index == 0x7FFF {
                            let start = data_base + offset as usize;
                            data.get(start..start + length as usize)
                                .unwrap_or(&[])
                                .to_vec()
                        } else {
                            let sib = sibling_archive_path(vpk_path, archive_index);
                            let sib_data = std::fs::read(&sib).unwrap_or_default();
                            let start = offset as usize;
                            sib_data
                                .get(start..start + length as usize)
                                .unwrap_or(&[])
                                .to_vec()
                        };
                        content.extend_from_slice(&owned);
                    }
                    return Ok(Some(content));
                }
            }
        }
    }
    Ok(None)
}

fn vpk_unpack_opts(
    vpk_path: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    let data = std::fs::read(vpk_path)?;
    if data.len() < 4 {
        bail!("file too small");
    }
    let sig = u32::from_le_bytes(data[0..4].try_into().unwrap());
    if sig != VPK_ID && sig != FPX_ID {
        // Vampire: The Masquerade - Bloodlines VPK (footer directory)
        return vtmb_unpack(vpk_path, out_dir, opts);
    }
    let mut r = Reader::new(&data);
    let _sig = r.u32()?;
    let version = r.u32()?;
    let dir_len = r.u32()? as usize;
    if version == 196610 {
        // Titanfall VPK 2.3 (version 0x30002): header has one extra
        // u32 and entries carry blocks that are either stored
        // (compressed == uncompressed) or LZHAM-compressed.
        let _ = r.u32()?;
        return tf_vpk_unpack(vpk_path, &data, r.pos, dir_len, out_dir, opts);
    }
    if version == 2 {
        let _ = r.u32()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
    }
    let data_base = r.pos + dir_len;
    let mut entries: Vec<VpkEntry> = Vec::new();
    loop {
        let ext = r.cstr();
        if ext.is_empty() {
            break;
        }
        loop {
            let path = r.cstr();
            if path.is_empty() {
                break;
            }
            loop {
                let name = r.cstr();
                if name.is_empty() {
                    break;
                }
                let crc = r.u32()?;
                let preload_count = r.u16()? as usize;
                let archive_index = r.u16()?;
                let offset = r.u32()?;
                let length = r.u32()?;
                let _term = r.u16()?;
                let preload = r.bytes(preload_count)?.to_vec();
                entries.push(VpkEntry {
                    ext: ext.clone(),
                    path: path.clone(),
                    name,
                    crc,
                    preload,
                    archive_index,
                    offset,
                    length,
                });
            }
        }
    }
    std::fs::create_dir_all(out_dir)?;
    init_unpack_log(out_dir, vpk_path, opts)?;
    // Read each sibling archive once instead of once per entry.
    let mut siblings: HashMap<u16, Vec<u8>> = HashMap::new();
    for e in &entries {
        if e.length > 0 && e.archive_index != 0x7FFF {
            siblings.entry(e.archive_index).or_insert_with(|| {
                let sib = sibling_archive_path(vpk_path, e.archive_index);
                std::fs::read(&sib).unwrap_or_default()
            });
        }
    }
    let jobs: Vec<(String, PathBuf)> = entries
        .iter()
        .map(|e| {
            let rel = if e.path == " " {
                format!("{}.{}", e.name, e.ext)
            } else {
                format!("{}/{}.{}", e.path, e.name, e.ext)
            };
            let outp = package_dest_path(vpk_path, out_dir, &rel, opts);
            (rel, outp)
        })
        .collect();
    let data_ref: &[u8] = &data;
    let written = parallel_for(entries.len(), |i| {
        let e = &entries[i];
        let (rel, outp) = &jobs[i];
        let mut content = e.preload.clone();
        if e.length > 0 {
            let owned: &[u8] = if e.archive_index == 0x7FFF {
                let start = data_base + e.offset as usize;
                data_ref
                    .get(start..start + e.length as usize)
                    .unwrap_or(&[])
            } else {
                let empty: &[u8] = &[];
                siblings
                    .get(&e.archive_index)
                    .map(|sib| {
                        let start = e.offset as usize;
                        sib.get(start..start + e.length as usize).unwrap_or(&[])
                    })
                    .unwrap_or(empty)
            };
            content.extend_from_slice(owned);
        }
        if let Some(p) = outp.parent() {
            if let Err(err) = std::fs::create_dir_all(p) {
                return Err(format!("{}: {}", rel, err));
            }
        }
        match std::fs::write(outp, &content) {
            Ok(()) => Ok(content.len() as u64),
            Err(err) => Err(format!("{}: {}", rel, err)),
        }
    });
    let _ = entries.first().map(|e| e.crc);
    let mut report = UnpackReport {
        packages: 1,
        ..Default::default()
    };
    for (i, res) in written.into_iter().enumerate() {
        let rel = &jobs[i].0;
        match res {
            Ok(n) => {
                append_unpack_log(out_dir, rel, opts);
                report.add_entry(rel, n);
            }
            Err(e) => report.errors.push(e),
        }
    }
    Ok(report)
}

/// Parse a Titanfall VPK 2.3 directory file and unpack every entry.
/// Layout per decompiled Crowbar++ VpkFile.ReadEntries (version
/// 196610): tree of extension/path/stem strings, then per file crc u32,
/// preloadBytes u16, archiveIndex u16, followed by 1..N blocks of
/// 30 bytes (entryFlags u32, textureFlags u16, offset i64,
/// compressedSize u64, uncompressedSize u64) each followed by a u16
/// marker (0xFFFF = last block). Data lives in the directory file when
/// archiveIndex == 0x7FFF, otherwise in the sibling archive
/// `{base}_{NNN}.vpk` where `{base}` is the directory name without
/// `_dir`, stripped up to `client` when present (Respawn naming).
fn tf_vpk_unpack(
    dir_path: &Path,
    data: &[u8],
    dir_offset: usize,
    dir_len: usize,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    let _ = dir_len;
    let mut r = Reader::new(data);
    r.seek(dir_offset);

    struct TfBlock {
        offset: u64,
        compressed: u64,
        uncompressed: u64,
    }
    struct TfEntry {
        rel: String,
        preload: Vec<u8>,
        archive_index: u16,
        blocks: Vec<TfBlock>,
    }
    let mut entries: Vec<TfEntry> = Vec::new();
    'outer: loop {
        let ext = r.cstr();
        if ext.is_empty() {
            break;
        }
        loop {
            let path = r.cstr();
            if path.is_empty() {
                break;
            }
            loop {
                let name = r.cstr();
                if name.is_empty() {
                    break;
                }
                let _crc = r.u32()?;
                let preload_count = r.u16()? as usize;
                let archive_index = r.u16()?;
                let mut blocks: Vec<TfBlock> = Vec::new();
                loop {
                    if r.remaining() < 32 {
                        // Truncated directory: stop like the ++ (it
                        // catches the read exception and stops).
                        break 'outer;
                    }
                    let _entry_flags = r.u32()?;
                    let _texture_flags = r.u16()?;
                    let offset = r.u64()?;
                    let compressed = r.u64()?;
                    let uncompressed = r.u64()?;
                    let marker = r.u16()?;
                    blocks.push(TfBlock {
                        offset,
                        compressed,
                        uncompressed,
                    });
                    if marker == 0xFFFF {
                        break;
                    }
                }
                let preload = r.bytes(preload_count)?.to_vec();
                let rel = if path == " " {
                    format!("{}.{}", name, ext)
                } else {
                    format!("{}/{}.{}", path, name, ext)
                };
                entries.push(TfEntry {
                    rel,
                    preload,
                    archive_index,
                    blocks,
                });
            }
        }
    }

    std::fs::create_dir_all(out_dir)?;
    init_unpack_log(out_dir, dir_path, opts)?;
    let mut report = UnpackReport {
        packages: 1,
        ..Default::default()
    };
    let mut sibling_cache: HashMap<u16, Vec<u8>> = HashMap::new();
    for e in &entries {
        let mut content = e.preload.clone();
        // Data source: the directory file itself for archiveIndex
        // 0x7FFF, else the sibling `{base}_{NNN}.vpk`.
        if e.archive_index != 0x7FFF && !sibling_cache.contains_key(&e.archive_index) {
            let sib = tf_archive_path(dir_path, e.archive_index);
            let bytes = std::fs::read(&sib)
                .map_err(|err| anyhow::anyhow!("missing VPK archive {}: {}", sib.display(), err))?;
            sibling_cache.insert(e.archive_index, bytes);
        }
        let data_file: &[u8] = if e.archive_index == 0x7FFF {
            data
        } else {
            sibling_cache.get(&e.archive_index).map(|v| v.as_slice()).unwrap_or(&[])
        };
        for b in &e.blocks {
            let start = b.offset as usize;
            let csize = b.compressed as usize;
            let usize_ = b.uncompressed as usize;
            let raw = data_file
                .get(start..start.saturating_add(csize))
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "VPK block out of range for {} (offset {} size {} in {})",
                        e.rel,
                        b.offset,
                        csize,
                        data_file.len()
                    )
                })?;
            if b.compressed == b.uncompressed {
                content.extend_from_slice(raw);
            } else {
                let unpacked = crate::lzham::decompress_titanfall(raw, usize_)
                    .map_err(|err| anyhow::anyhow!("{}: {}", e.rel, err))?;
                content.extend_from_slice(&unpacked);
            }
        }
        let outp = package_dest_path(dir_path, out_dir, &e.rel, opts);
        if let Some(p) = outp.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&outp, &content)?;
        append_unpack_log(out_dir, &e.rel, opts);
        report.add_entry(&e.rel, content.len() as u64);
    }
    Ok(report)
}

/// Sibling archive path for a Titanfall VPK directory file:
/// `englishclient_mp_airbase.bsp_dir.vpk` -> `client_mp_airbase.bsp_004.vpk`
/// (strips the locale prefix up to `client`, as in the ++).
fn tf_archive_path(dir_file: &Path, index: u16) -> PathBuf {
    let file_name = dir_file
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let lower = file_name.to_lowercase();
    let base: String = if let Some(stripped) = lower.strip_suffix("_dir.vpk") {
        file_name[..stripped.len()].to_string()
    } else if let Some(stripped) = lower.strip_suffix("_fdr.fpx") {
        file_name[..stripped.len()].to_string()
    } else {
        dir_file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let lower_base = base.to_lowercase();
    let trimmed: &str = match lower_base.find("client") {
        Some(pos) => &base[pos..],
        None => &base,
    };
    let name = format!("{}_{:03}.vpk", trimmed, index);
    match dir_file.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.join(name),
        _ => PathBuf::from(name),
    }
}

pub fn vpk_pack(folder: &Path, out_path: &Path) -> Result<usize> {
    vpk_write(folder, out_path, None)
}

/// Multi-file VPK pack (Crowbar++ PackOptionMultiFileVpk): the
/// directory file (`*_dir.vpk`, header + tree only) plus sibling
/// archives (`*_000.vpk`, `*_001.vpk`, ...) holding whole files.
/// `chunk_bytes` caps each archive (0 = a single archive); a file
/// larger than the cap gets an archive of its own.
pub fn vpk_pack_multi(folder: &Path, out_path: &Path, chunk_bytes: u64) -> Result<usize> {
    let dir_path = normalize_dir_vpk_path(out_path);
    vpk_write(folder, &dir_path, Some(chunk_bytes))
}

pub fn normalize_dir_vpk_path(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if s.to_lowercase().ends_with("_dir.vpk") {
        return p.to_path_buf();
    }
    let stem = p
        .file_stem()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_else(|| "package".to_string());
    let name = format!("{}_dir.vpk", stem);
    match p.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(name),
        _ => PathBuf::from(name),
    }
}

fn vpk_write(folder: &Path, out_path: &Path, split: Option<u64>) -> Result<usize> {
    // Group files by (extension, directory) for the VPK tree.
    let mut tree: BTreeMap<String, BTreeMap<String, Vec<PathBuf>>> = BTreeMap::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, out)?;
            } else {
                out.push(p);
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(folder, &mut files)?;
    files.sort();
    for f in &files {
        let rel = f.strip_prefix(folder).unwrap_or(f);
        let ext = rel
            .extension()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parent = rel
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let dir_key = if parent.is_empty() { " ".to_string() } else { parent };
        tree.entry(ext).or_default().entry(dir_key).or_default().push(f.clone());
    }

    let mut tree_bytes: Vec<u8> = Vec::new();
    let mut inline_blobs: Vec<Vec<u8>> = Vec::new();
    let mut archives: Vec<Vec<u8>> = vec![Vec::new()];
    let mut inline_offset: u32 = 0;
    let mut arch_idx: usize = 0;
    let mut arch_off: u64 = 0;
    for (ext, dirs) in &tree {
        tree_bytes.extend_from_slice(ext.as_bytes());
        tree_bytes.push(0);
        for (dir, fs) in dirs {
            tree_bytes.extend_from_slice(dir.as_bytes());
            tree_bytes.push(0);
            for f in fs {
                let stem = f
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                tree_bytes.extend_from_slice(stem.as_bytes());
                tree_bytes.push(0);
                let bytes = std::fs::read(f)?;
                let len = bytes.len() as u32;
                tree_bytes.extend_from_slice(&crc32(&bytes).to_le_bytes());
                tree_bytes.extend_from_slice(&0u16.to_le_bytes()); // preload
                let (arc, off) = if let Some(chunk) = split {
                    if chunk > 0 && arch_off > 0 && arch_off + len as u64 > chunk {
                        arch_idx += 1;
                        arch_off = 0;
                        archives.push(Vec::new());
                    }
                    let o = arch_off as u32;
                    archives[arch_idx].extend_from_slice(&bytes);
                    arch_off += len as u64;
                    (arch_idx as u16, o)
                } else {
                    let o = inline_offset;
                    inline_offset += len;
                    inline_blobs.push(bytes);
                    (0x7FFFu16, o)
                };
                tree_bytes.extend_from_slice(&arc.to_le_bytes());
                tree_bytes.extend_from_slice(&off.to_le_bytes());
                tree_bytes.extend_from_slice(&len.to_le_bytes());
                tree_bytes.extend_from_slice(&0xFFFFu16.to_le_bytes());
            }
            tree_bytes.push(0); // end filenames
        }
        tree_bytes.push(0); // end paths
    }
    tree_bytes.push(0); // end extensions

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&0x55AA_1234u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(tree_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&tree_bytes);
    if split.is_none() {
        for b in &inline_blobs {
            out.extend_from_slice(b);
        }
    }
    std::fs::File::create(out_path)?.write_all(&out)?;
    if let Some(_chunk) = split {
        for (i, data) in archives.iter().enumerate() {
            let sib = sibling_archive_path(out_path, i as u16);
            std::fs::File::create(&sib)?.write_all(data)?;
        }
    }
    Ok(files.len())
}

// ---------------- VTMB VPK (footer directory) ----------------

fn vtmb_unpack(
    vpk_path: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    let data = std::fs::read(vpk_path)?;
    if data.len() < 9 || data[data.len() - 1] != 0 {
        bail!("not a VPK/FPX/VTMB archive");
    }
    let footer = data.len() - 9;
    let entry_count = u32::from_le_bytes(data[footer..footer + 4].try_into().unwrap()) as usize;
    let dir_off = u32::from_le_bytes(data[footer + 4..footer + 8].try_into().unwrap()) as usize;
    if entry_count == 0 || entry_count > 1_000_000 || dir_off >= footer {
        bail!("not a VTMB VPK (bad footer)");
    }
    let mut r = Reader::new(&data);
    r.seek(dir_off);
    let mut report = UnpackReport {
        packages: 1,
        ..Default::default()
    };
    std::fs::create_dir_all(out_dir)?;
    init_unpack_log(out_dir, vpk_path, opts)?;
    for _ in 0..entry_count {
        let name_len = r.u32()? as usize;
        if name_len == 0 || name_len > 260 || r.pos + name_len + 8 > footer {
            bail!("bad VTMB entry");
        }
        let name = String::from_utf8_lossy(r.bytes(name_len)?).into_owned();
        let data_off = r.u32()? as usize;
        let data_len = r.u32()? as usize;
        let bytes = data
            .get(data_off..data_off + data_len)
            .unwrap_or(&[]);
        let outp = package_dest_path(vpk_path, out_dir, &name, opts);
        if let Some(p) = outp.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&outp, bytes)?;
        append_unpack_log(out_dir, &name, opts);
        report.add_entry(&name, bytes.len() as u64);
    }
    if r.pos != footer {
        bail!(
            "bad VTMB directory (ends at {}, footer at {})",
            r.pos,
            footer
        );
    }
    Ok(report)
}

// ---------------- APK (Fairy Tale Busters) ----------------
// Layout per decompiled Crowbar++ ApkFile: header (id=9047,
// offsetOfFiles, fileCount, offsetOfDirectory), file data blob,
// directory entries (nameSize, path NUL, dataOffset, dataSize,
// nextEntryOffset, unknown) each 16 bytes after the name.

const APK_ID: u32 = 9047;

pub fn apk_unpack(apk_path: &Path, out_dir: &Path) -> Result<usize> {
    apk_unpack_opts(apk_path, out_dir, &UnpackOptions::default()).map(|r| r.files)
}

fn apk_unpack_opts(
    apk_path: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    let data = std::fs::read(apk_path)?;
    let mut r = Reader::new(&data);
    let id = r.u32()?;
    if id != APK_ID {
        bail!("not an APK package (id {})", id);
    }
    let _offset_of_files = r.u32()?;
    let file_count = r.u32()? as usize;
    let dir_off = r.u32()? as usize;
    if file_count > 1_000_000 {
        bail!("implausible APK file count {}", file_count);
    }
    r.seek(dir_off);
    std::fs::create_dir_all(out_dir)?;
    init_unpack_log(out_dir, apk_path, opts)?;
    let mut report = UnpackReport {
        packages: 1,
        ..Default::default()
    };
    for _ in 0..file_count {
        let _name_size = r.u32()?;
        let name = r.cstr().replace('\\', "/");
        let data_off = r.u32()? as usize;
        let data_size = r.u32()? as usize;
        let _next = r.u32()?;
        let _unknown = r.u32()?;
        let bytes = data.get(data_off..data_off + data_size).unwrap_or(&[]);
        let outp = package_dest_path(apk_path, out_dir, &name, opts);
        if let Some(p) = outp.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&outp, bytes)?;
        append_unpack_log(out_dir, &name, opts);
        report.add_entry(&name, bytes.len() as u64);
    }
    Ok(report)
}

pub fn apk_pack(folder: &Path, out_path: &Path) -> Result<usize> {
    let mut files: Vec<PathBuf> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, out)?;
            } else {
                out.push(p);
            }
        }
        Ok(())
    }
    walk(folder, &mut files)?;
    files.sort();
    let mut blobs: Vec<(String, Vec<u8>)> = Vec::new();
    for f in &files {
        let rel = f
            .strip_prefix(folder)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        blobs.push((rel, std::fs::read(f)?));
    }
    let header_size = 16u32;
    let mut offset = header_size;
    let mut dir_bytes: Vec<u8> = Vec::new();
    let mut data_bytes: Vec<u8> = Vec::new();
    for (i, (rel, bytes)) in blobs.iter().enumerate() {
        let entry_size = 4 + (rel.len() as u32 + 1) + 16;
        let next_off = if i + 1 < blobs.len() { entry_size } else { 0 };
        dir_bytes.extend_from_slice(&((rel.len() as u32) + 1).to_le_bytes());
        dir_bytes.extend_from_slice(rel.as_bytes());
        dir_bytes.push(0);
        dir_bytes.extend_from_slice(&offset.to_le_bytes());
        dir_bytes.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        dir_bytes.extend_from_slice(&next_off.to_le_bytes());
        dir_bytes.extend_from_slice(&0u32.to_le_bytes());
        data_bytes.extend_from_slice(bytes);
        offset += bytes.len() as u32;
    }
    let dir_off = header_size + data_bytes.len() as u32;
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&APK_ID.to_le_bytes());
    out.extend_from_slice(&header_size.to_le_bytes());
    out.extend_from_slice(&(blobs.len() as u32).to_le_bytes());
    out.extend_from_slice(&dir_off.to_le_bytes());
    out.extend_from_slice(&data_bytes);
    out.extend_from_slice(&dir_bytes);
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::File::create(out_path)?.write_all(&out)?;
    Ok(blobs.len())
}

// ---------------- HFS (HfsFile) ----------------

fn hfs_unpack_opts(
    input: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    let data = std::fs::read(input)?;
    let entries = crate::hfs::parse_hfs(&data)?;
    init_unpack_log(out_dir, input, opts)?;
    let mut report = UnpackReport {
        packages: 1,
        ..Default::default()
    };
    for e in &entries {
        let rel = e.display_name.replace('\\', "/");
        let rel = rel.trim_start_matches('/');
        if rel.is_empty() || e.compressed_size == 0 {
            continue;
        }
        let start = e.data_offset;
        let end = start.saturating_add(e.compressed_size as usize);
        if end > data.len() {
            continue;
        }
        let dest = package_dest_path(input, out_dir, rel, opts);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&dest, &data[start..end])?;
        append_unpack_log(out_dir, &format!("Unpacked \"{}\"", rel), opts);
        report.add_entry(rel, (end - start) as u64);
    }
    Ok(report)
}

// ---------------- Unified dispatch (Crowbar++ SourcePackage) ----------------
// Format selection by extension, as in SourcePackage.Create:
// .apk -> Apk, .fpx/.vpk -> Vpk (FPX shares the Valve layout with its
// own signature and _fdr/_NNN.fpx siblings), .gma -> Gma. Packing in
// the ++ only produces .gma/.vpk; .apk packing mirrors the reader
// layout, .fpx packing is not offered.

fn ext_lower(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn unpack_package(input: &Path, out_dir: &Path) -> Result<usize> {
    unpack_package_with(input, out_dir, &UnpackOptions::default())
}

pub fn unpack_package_with(
    input: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<usize> {
    unpack_package_report_with(input, out_dir, opts).map(|r| r.files)
}

/// Unpack a single package and return a detailed report.
pub fn unpack_package_report_with(
    input: &Path,
    out_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    match ext_lower(input).as_str() {
        "gma" => gma_unpack_opts(input, out_dir, opts),
        "apk" => apk_unpack_opts(input, out_dir, opts),
        "fpx" | "vpk" => vpk_unpack_opts(input, out_dir, opts),
        "hfs" => hfs_unpack_opts(input, out_dir, opts),
        other => bail!("unsupported package type .{}", other),
    }
}

/// Resolve the directory file for a VPK/FPX candidate, mirroring
/// SourcePackageVpk.SetDirectoryPathFileName: `_dir.vpk`/`_fdr.fpx`
/// stay as-is; `foo_000.vpk` resolves to `foo_dir.vpk`; `foo_000.fpx`
/// to `foo_fdr.fpx`. Returns None when no directory file exists.
fn resolve_vpk_dir_file(path: &Path) -> Option<PathBuf> {
    let file_name = path.file_name()?.to_string_lossy().into_owned();
    let lower = file_name.to_lowercase();
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if lower.ends_with("_dir.vpk") || lower.ends_with("_fdr.fpx") {
        return Some(path.to_path_buf());
    }
    let dir_suffix = if ext == "fpx" { "fdr.fpx" } else { "dir.vpk" };
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let candidate_name = if let Some(pos) = stem.rfind('_') {
        let tail = &stem[pos + 1..];
        if tail.len() == 3 && tail.chars().all(|c| c.is_ascii_digit()) {
            format!("{}{}", &stem[..=pos], dir_suffix)
        } else {
            return None;
        }
    } else {
        return None;
    };
    let cand = path.with_file_name(candidate_name);
    if cand.exists() {
        Some(cand)
    } else {
        None
    }
}

fn collect_package_files(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if recursive {
                collect_package_files(&p, true, out)?;
            }
            continue;
        }
        let ext = ext_lower(&p);
        if !matches!(ext.as_str(), "gma" | "vpk" | "fpx" | "apk" | "hfs") {
            continue;
        }
        if matches!(ext.as_str(), "vpk" | "fpx") {
            if let Some(dir_file) = resolve_vpk_dir_file(&p) {
                out.push(dir_file);
            }
            continue;
        }
        out.push(p);
    }
    Ok(())
}

/// Crowbar++ Unpack Folder / Folder and subfolders modes: collect every
/// package (.gma/.vpk/.fpx/.apk) in `folder` (recursively when asked),
/// resolve VPK/FPX sibling archives to their directory file and unpack
/// each one into `out_dir` honouring UnpackOptions. Returns
/// (packages unpacked, files unpacked).
pub fn unpack_folder(
    folder: &Path,
    out_dir: &Path,
    recursive: bool,
    opts: &UnpackOptions,
) -> Result<(usize, usize)> {
    let report = unpack_folder_report(folder, out_dir, recursive, opts)?;
    Ok((report.packages, report.files))
}

/// Unpack every package in a folder in parallel across CPU cores and
/// return the aggregated report.
pub fn unpack_folder_report(
    folder: &Path,
    out_dir: &Path,
    recursive: bool,
    opts: &UnpackOptions,
) -> Result<UnpackReport> {
    if !folder.is_dir() {
        bail!("unpack folder does not exist: {}", folder.display());
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    collect_package_files(folder, recursive, &mut candidates)?;
    // Deduplicate resolved directory files (sibling _NNN archives and
    // _dir files collapse to the same directory package).
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut packages: Vec<PathBuf> = Vec::new();
    for c in candidates {
        let key = std::fs::canonicalize(&c).unwrap_or_else(|_| c.clone());
        if seen.iter().any(|s| s == &key) {
            continue;
        }
        seen.push(key);
        packages.push(c);
    }
    let mut pkg_opts = opts.clone();
    // Workers do not touch unpack-log.txt; the folder driver writes it
    // sequentially in package order after all extractions finish.
    pkg_opts.log_file = false;
    if opts.log_file {
        std::fs::create_dir_all(out_dir)?;
        let mut f = if opts.append_log {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(out_dir.join("unpack-log.txt"))?
        } else {
            std::fs::File::create(out_dir.join("unpack-log.txt"))?
        };
        writeln!(
            f,
            "Unpacking folder \"{}\" to \"{}\" ...",
            folder.display(),
            out_dir.display()
        )?;
    }
    let results = parallel_for(packages.len(), |i| {
        unpack_package_report_with(&packages[i], out_dir, &pkg_opts)
            .map_err(|e| format!("{:#}", e))
    });
    let mut report = UnpackReport::default();
    for (i, res) in results.into_iter().enumerate() {
        let pkg = &packages[i];
        match res {
            Ok(mut rep) => {
                if opts.log_file {
                    if let Ok(mut f) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(out_dir.join("unpack-log.txt"))
                    {
                        let _ = writeln!(
                            f,
                            "Unpacking from \"{}\" to \"{}\" ...",
                            pkg.display(),
                            out_dir.display()
                        );
                        for (rel, _) in &rep.entries {
                            let _ = writeln!(f, "{}", rel);
                        }
                    }
                }
                report.package_runs.push((
                    pkg.display().to_string(),
                    rep.files,
                    rep.bytes,
                ));
                rep.packages = 1;
                report.merge(rep);
            }
            Err(e) => {
                // Folder modes skip packages that fail to parse (the ++
                // logs the error and continues with the next package).
                let msg = format!("{}: {}", pkg.display(), e);
                if opts.log_file {
                    append_unpack_log(out_dir, &format!("ERROR: {}", msg), opts);
                }
                report.errors.push(msg);
            }
        }
    }
    Ok(report)
}

/// List the internal file paths of a VPK/FPX/Titanfall-VPK/VTMB-VPK
/// without extracting data (used by the ++ Create Models Folder Tree
/// mode, which only needs entry paths).
pub fn list_vpk_entries(vpk_path: &Path) -> Result<Vec<String>> {
    let data = std::fs::read(vpk_path)?;
    if data.len() < 4 {
        bail!("file too small");
    }
    let sig = u32::from_le_bytes(data[0..4].try_into().unwrap());
    if sig != VPK_ID && sig != FPX_ID {
        // VTMB footer VPK
        if data.len() < 9 || data[data.len() - 1] != 0 {
            bail!("not a VPK/FPX/VTMB archive");
        }
        let footer = data.len() - 9;
        let entry_count =
            u32::from_le_bytes(data[footer..footer + 4].try_into().unwrap()) as usize;
        let dir_off =
            u32::from_le_bytes(data[footer + 4..footer + 8].try_into().unwrap()) as usize;
        if entry_count == 0 || entry_count > 1_000_000 || dir_off >= footer {
            bail!("not a VTMB VPK (bad footer)");
        }
        let mut r = Reader::new(&data);
        r.seek(dir_off);
        let mut out = Vec::new();
        for _ in 0..entry_count {
            let name_len = r.u32()? as usize;
            if name_len == 0 || name_len > 260 || r.pos + name_len + 8 > footer {
                bail!("bad VTMB entry");
            }
            out.push(String::from_utf8_lossy(r.bytes(name_len)?).replace('\\', "/"));
            r.seek(r.pos + 8);
        }
        return Ok(out);
    }
    let mut r = Reader::new(&data);
    let _sig = r.u32()?;
    let version = r.u32()?;
    let _dir_len = r.u32()? as usize;
    if version == 196610 {
        let _ = r.u32()?;
        let mut out = Vec::new();
        'tf: loop {
            let ext = r.cstr();
            if ext.is_empty() {
                break;
            }
            loop {
                let path = r.cstr();
                if path.is_empty() {
                    break;
                }
                loop {
                    let name = r.cstr();
                    if name.is_empty() {
                        break;
                    }
                    let _crc = r.u32()?;
                    let preload_count = r.u16()? as usize;
                    let _archive = r.u16()?;
                    loop {
                        if r.remaining() < 32 {
                            break 'tf;
                        }
                        let _flags = r.u32()?;
                        let _tex = r.u16()?;
                        let _offset = r.u64()?;
                        let _csize = r.u64()?;
                        let _usize = r.u64()?;
                        let marker = r.u16()?;
                        if marker == 0xFFFF {
                            break;
                        }
                    }
                    let _ = r.bytes(preload_count)?;
                    out.push(if path == " " {
                        format!("{}.{}", name, ext)
                    } else {
                        format!("{}/{}.{}", path, name, ext)
                    });
                }
            }
        }
        return Ok(out);
    }
    if version == 2 {
        let _ = r.u32()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
    }
    let mut out = Vec::new();
    loop {
        let ext = r.cstr();
        if ext.is_empty() {
            break;
        }
        loop {
            let path = r.cstr();
            if path.is_empty() {
                break;
            }
            loop {
                let name = r.cstr();
                if name.is_empty() {
                    break;
                }
                let _crc = r.u32()?;
                let preload_count = r.u16()? as usize;
                let _archive = r.u16()?;
                let _offset = r.u32()?;
                let _length = r.u32()?;
                let _term = r.u16()?;
                let _ = r.bytes(preload_count)?;
                out.push(if path == " " {
                    format!("{}.{}", name, ext)
                } else {
                    format!("{}/{}.{}", path, name, ext)
                });
            }
        }
    }
    Ok(out)
}

/// Summary of Crowbar++ `Unpacker.UnpackFolderTree` (Setup Games
/// "Create Models Folder Tree"): scan all *.vpk recursively under the
/// game setup's game path and create the directories of every
/// `models/...` entry inside that game path.
#[derive(Debug, Clone, Default)]
pub struct ModelsFolderTree {
    pub packages_scanned: usize,
    pub packages_failed: usize,
    pub model_entries: usize,
    pub dirs_created: usize,
}

pub fn create_models_folder_tree(game_path: &Path) -> Result<ModelsFolderTree> {
    if !game_path.is_dir() {
        bail!("game path does not exist: {}", game_path.display());
    }
    // Collect *.vpk recursively, resolving _NNN siblings to their dir file.
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out)?;
            } else if ext_lower(&p) == "vpk" {
                if let Some(dir_file) = resolve_vpk_dir_file(&p) {
                    out.push(dir_file);
                }
            }
        }
        Ok(())
    }
    let mut candidates = Vec::new();
    walk(game_path, &mut candidates)?;
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut summary = ModelsFolderTree::default();
    for pkg in candidates {
        let key = std::fs::canonicalize(&pkg).unwrap_or_else(|_| pkg.clone());
        if seen.iter().any(|s| s == &key) {
            continue;
        }
        seen.push(key);
        summary.packages_scanned += 1;
        let entries = match list_vpk_entries(&pkg) {
            Ok(e) => e,
            Err(_) => {
                summary.packages_failed += 1;
                continue;
            }
        };
        for rel in entries {
            if !rel.to_lowercase().starts_with("models/") {
                continue;
            }
            summary.model_entries += 1;
            let rel_path = Path::new(&rel);
            let Some(parent) = rel_path.parent() else {
                continue;
            };
            // Safety: never escape the game path.
            if parent.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
                continue;
            }
            if parent.as_os_str().is_empty() {
                continue;
            }
            let target = game_path.join(parent);
            if !target.exists() {
                std::fs::create_dir_all(&target)?;
                summary.dirs_created += 1;
            }
        }
    }
    Ok(summary)
}

pub fn pack_package(folder: &Path, out_path: &Path) -> Result<usize> {
    match ext_lower(out_path).as_str() {
        "vpk" => vpk_pack(folder, out_path),
        "apk" => apk_pack(folder, out_path),
        "gma" | "" => gma_pack(folder, out_path),
        other => bail!(
            "unsupported pack format .{} (use .gma, .vpk or .apk)",
            other
        ),
    }
}
