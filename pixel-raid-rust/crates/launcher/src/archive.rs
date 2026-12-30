use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};

use flate2::read::{DeflateDecoder, GzDecoder};

/// Normalizes and validates an archive member path strictly against ZipSlip / traversal attacks.
pub fn sanitize_rel_path(raw: &str) -> Result<PathBuf, String> {
    if raw.contains('\0') {
        return Err("Archive path contains NUL byte".into());
    }
    let normalized = raw.replace('\\', "/");
    let trimmed = normalized.trim_start_matches("./");
    if trimmed.is_empty() || trimmed == "." {
        return Ok(PathBuf::new());
    }
    if trimmed.starts_with('/') || trimmed.contains(':') {
        return Err(format!("Refusing absolute or drive-prefixed archive path: {raw}"));
    }

    let mut clean = PathBuf::new();
    for part in trimmed.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return Err(format!("Refusing path-traversal archive entry: {raw}"));
        }
        clean.push(part);
    }
    for comp in clean.components() {
        match comp {
            Component::Normal(_) => {}
            _ => return Err(format!("Refusing unsafe path component in archive: {raw}")),
        }
    }
    Ok(clean)
}

#[inline]
fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

#[inline]
fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

pub fn extract_zip_safe(archive_path: &Path, dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let bytes = fs::read(archive_path)
        .map_err(|e| format!("Failed reading ZIP {}: {e}", archive_path.display()))?;
    extract_zip_bytes_safe(&bytes, dest_dir)
}

pub fn extract_zip_bytes_safe(bytes: &[u8], dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
    if bytes.len() < 22 {
        return Err("ZIP archive is truncated.".into());
    }
    let min_offset = bytes.len().saturating_sub(65_557);
    let mut eocd_pos = None;
    let mut pos = bytes.len() - 22;
    loop {
        if &bytes[pos..pos + 4] == b"PK\x05\x06" {
            let comment_len = le_u16(&bytes[pos + 20..pos + 22]) as usize;
            if pos + 22 + comment_len == bytes.len() {
                eocd_pos = Some(pos);
                break;
            }
        }
        if pos == min_offset {
            break;
        }
        pos -= 1;
    }
    let eocd = eocd_pos.ok_or_else(|| "Invalid ZIP file: EOCD signature not found.".to_string())?;
    let total_entries = le_u16(&bytes[eocd + 10..eocd + 12]) as usize;
    let cd_size = le_u32(&bytes[eocd + 12..eocd + 16]) as usize;
    let cd_offset = le_u32(&bytes[eocd + 16..eocd + 20]) as usize;
    if cd_offset.saturating_add(cd_size) > bytes.len() {
        return Err("ZIP Central Directory extends past end of file.".into());
    }

    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed creating extraction dir {}: {e}", dest_dir.display()))?;

    let mut extracted = Vec::new();
    let mut cur = cd_offset;

    for _ in 0..total_entries {
        if cur + 46 > bytes.len() || &bytes[cur..cur + 4] != b"PK\x01\x02" {
            return Err("Corrupt ZIP Central Directory entry.".into());
        }
        let method = le_u16(&bytes[cur + 10..cur + 12]);
        let crc = le_u32(&bytes[cur + 16..cur + 20]);
        let comp_size = le_u32(&bytes[cur + 20..cur + 24]) as usize;
        let uncomp_size = le_u32(&bytes[cur + 24..e_off(cur, 28)]) as usize;
        let name_len = le_u16(&bytes[cur + 28..cur + 30]) as usize;
        let extra_len = le_u16(&bytes[cur + 30..cur + 32]) as usize;
        let comment_len = le_u16(&bytes[cur + 32..cur + 34]) as usize;
        let ext_attrs = le_u32(&bytes[cur + 38..cur + 42]);
        let local_off = le_u32(&bytes[cur + 42..cur + 46]) as usize;

        let name_start = cur + 46;
        let name_end = name_start + name_len;
        let next_cur = name_end + extra_len + comment_len;
        if next_cur > bytes.len() {
            return Err("Truncated ZIP Central Directory entry.".into());
        }
        let raw_name = std::str::from_utf8(&bytes[name_start..name_end])
            .map_err(|_| "ZIP entry filename is not valid UTF-8.".to_string())?;
        let unix_mode = (ext_attrs >> 16) & 0o170000;
        if unix_mode == 0o120000 {
            return Err(format!("Refusing symlink entry inside ZIP: {raw_name}"));
        }

        let rel = sanitize_rel_path(raw_name)?;
        if !rel.as_os_str().is_empty() {
            let out_path = dest_dir.join(&rel);
            if raw_name.ends_with('/') || raw_name.ends_with('\\') {
                fs::create_dir_all(&out_path)
                    .map_err(|e| format!("Failed creating dir {}: {e}", out_path.display()))?;
            } else {
                if local_off + 30 > bytes.len() || &bytes[local_off..local_off + 4] != b"PK\x03\x04" {
                    return Err(format!("Missing local file header for ZIP entry {raw_name}"));
                }
                let l_name = le_u16(&bytes[local_off + 26..local_off + 28]) as usize;
                let l_extra = le_u16(&bytes[local_off + 28..local_off + 30]) as usize;
                let data_start = local_off + 30 + l_name + l_extra;
                let data_end = data_start
                    .checked_add(comp_size)
                    .ok_or_else(|| "ZIP compressed size overflow".to_string())?;
                if data_end > bytes.len() {
                    return Err(format!("Truncated ZIP payload for {raw_name}"));
                }
                let payload = &bytes[data_start..data_end];
                let decoded = match method {
                    0 => payload.to_vec(),
                    8 => {
                        let mut dec = DeflateDecoder::new(payload);
                        let mut out = Vec::with_capacity(uncomp_size);
                        dec.read_to_end(&mut out)
                            .map_err(|e| format!("Deflate decode error for {raw_name}: {e}"))?;
                        out
                    }
                    other => {
                        return Err(format!(
                            "Unsupported ZIP compression method {other} for {raw_name}"
                        ))
                    }
                };
                if decoded.len() != uncomp_size || crc32fast::hash(&decoded) != crc {
                    return Err(format!("ZIP CRC-32 or length mismatch for {raw_name}"));
                }
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed creating dir {}: {e}", parent.display()))?;
                }
                fs::write(&out_path, &decoded)
                    .map_err(|e| format!("Failed writing {}: {e}", out_path.display()))?;
                set_unix_exec_if_needed(&out_path, (ext_attrs >> 16) as u32);
                extracted.push(out_path);
            }
        }
        cur = next_cur;
    }

    Ok(extracted)
}

#[inline]
const fn e_off(cur: usize, off: usize) -> usize {
    cur + off
}

fn parse_octal(field: &[u8]) -> Result<u64, String> {
    let s = std::str::from_utf8(field)
        .unwrap_or("")
        .trim_matches(|c: char| c == '\0' || c == ' ');
    if s.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(s, 8).map_err(|_| format!("Invalid tar octal header field: {s}"))
}

fn cstr_field(field: &[u8]) -> String {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).to_string()
}

pub fn extract_tar_gz_safe(archive_path: &Path, dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let file = File::open(archive_path)
        .map_err(|e| format!("Failed opening tar.gz {}: {e}", archive_path.display()))?;
    let mut gz = GzDecoder::new(BufReader::new(file));
    extract_tar_reader_safe(&mut gz, dest_dir)
}

fn extract_tar_reader_safe<R: Read>(reader: &mut R, dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed creating extraction dir {}: {e}", dest_dir.display()))?;

    let mut hdr = [0u8; 512];
    let mut extracted = Vec::new();
    let mut long_name: Option<String> = None;

    loop {
        match reader.read_exact(&mut hdr) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(format!("Failed reading tar header: {e}")),
        }
        if hdr.iter().all(|&b| b == 0) {
            break;
        }

        let size = parse_octal(&hdr[124..136])? as usize;
        let mode = parse_octal(&hdr[100..108]).unwrap_or(0o644) as u32;
        let typeflag = hdr[156];

        let mut payload = vec![0u8; size];
        if size > 0 {
            reader
                .read_exact(&mut payload)
                .map_err(|e| format!("Truncated tar entry payload: {e}"))?;
            let rem = size % 512;
            if rem != 0 {
                let mut pad = [0u8; 512];
                reader
                    .read_exact(&mut pad[..512 - rem])
                    .map_err(|e| format!("Truncated tar padding: {e}"))?;
            }
        }

        if typeflag == b'L' {
            long_name = Some(cstr_field(&payload));
            continue;
        }
        if typeflag == b'x' || typeflag == b'g' {
            continue;
        }

        let raw_name = if let Some(ln) = long_name.take() {
            ln
        } else {
            let name = cstr_field(&hdr[0..100]);
            let prefix = cstr_field(&hdr[345..500]);
            if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            }
        };

        let rel = sanitize_rel_path(&raw_name)?;
        if rel.as_os_str().is_empty() {
            continue;
        }

        match typeflag {
            b'5' => {
                let dir_path = dest_dir.join(&rel);
                fs::create_dir_all(&dir_path)
                    .map_err(|e| format!("Failed creating dir {}: {e}", dir_path.display()))?;
            }
            b'0' | 0 => {
                let out_path = dest_dir.join(&rel);
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed creating dir {}: {e}", parent.display()))?;
                }
                fs::write(&out_path, &payload)
                    .map_err(|e| format!("Failed writing {}: {e}", out_path.display()))?;
                set_unix_exec_if_needed(&out_path, mode);
                extracted.push(out_path);
            }
            b'1' | b'2' | b'3' | b'4' | b'6' => {
                return Err(format!("Refusing unsafe tar entry type '{}' for {raw_name}", typeflag as char));
            }
            _ => {}
        }
    }

    Ok(extracted)
}

#[cfg(unix)]
fn set_unix_exec_if_needed(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    if (mode & 0o111) != 0 || path.extension().is_none() {
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
    }
}

#[cfg(not(unix))]
fn set_unix_exec_if_needed(_path: &Path, _mode: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_blocks_traversal_and_absolute_paths() {
        assert!(sanitize_rel_path("../../etc/passwd").is_err());
        assert!(sanitize_rel_path("a/../../b").is_err());
        assert!(sanitize_rel_path("/usr/bin/funtime").is_err());
        assert!(sanitize_rel_path("C:\\Windows\\System32\\cmd.exe").is_err());
        assert_eq!(sanitize_rel_path("./bin/funtime").unwrap(), PathBuf::from("bin/funtime"));
    }

    #[test]
    fn roundtrip_stored_zip_extraction() {
        let payload = b"hello funtime";
        let crc = crc32fast::hash(payload);
        let name = b"Funtime.txt";
        let mut zip = Vec::new();
        // Local file header
        zip.extend_from_slice(b"PK\x03\x04");
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name);
        zip.extend_from_slice(payload);

        let cd_offset = zip.len();
        zip.extend_from_slice(b"PK\x01\x02");
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(name);

        let cd_size = zip.len() - cd_offset;
        zip.extend_from_slice(b"PK\x05\x06");
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&(cd_size as u32).to_le_bytes());
        zip.extend_from_slice(&(cd_offset as u32).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());

        let tmp = std::env::temp_dir().join(format!("funtime-zip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let out = extract_zip_bytes_safe(&zip, &tmp).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(fs::read(tmp.join("Funtime.txt")).unwrap(), payload);
        let _ = fs::remove_dir_all(&tmp);
    }
}
