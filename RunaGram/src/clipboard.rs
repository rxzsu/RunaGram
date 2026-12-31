//! Native Windows clipboard reader for pasting files (videos, photos, docs) and screenshots via Ctrl+V.

use std::path::PathBuf;

/// Raw clipboard media captured under the clipboard lock; heavy encoding happens later
/// (off the UI thread) in [`resolve_clipboard_payload`].
pub enum ClipboardPayload {
    Files(Vec<PathBuf>),
    Png(Vec<u8>),
    Dib(Vec<u8>),
}

/// Reads files (`CF_HDROP`) or a screenshot (`"PNG"` / `CF_DIB`) from the OS clipboard.
/// Only copies raw bytes while the clipboard is open; returns `None` when the clipboard
/// holds plain text or is empty, so normal text paste proceeds.
#[cfg(windows)]
pub fn read_clipboard_payload() -> Option<ClipboardPayload> {
    use std::ffi::c_void;
    use std::ptr;

    const CF_DIB: u32 = 8;
    const CF_HDROP: u32 = 15;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(hwnd: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
        fn RegisterClipboardFormatW(name: *const u16) -> u32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(hmem: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(hmem: *mut c_void) -> i32;
        fn GlobalSize(hmem: *mut c_void) -> usize;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn DragQueryFileW(hdrop: *mut c_void, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    }

    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            eprintln!("[clipboard] OpenClipboard failed");
            return None;
        }
        struct Guard;
        impl Drop for Guard {
            fn drop(&mut self) {
                unsafe { CloseClipboard() };
            }
        }
        let _guard = Guard;

        // 1. Files copied from Explorer / desktop (videos, images, archives, docs).
        if IsClipboardFormatAvailable(CF_HDROP) != 0 {
            let hdrop = GetClipboardData(CF_HDROP);
            if !hdrop.is_null() {
                let count = DragQueryFileW(hdrop, u32::MAX, ptr::null_mut(), 0);
                let mut paths = Vec::with_capacity(count as usize);
                for i in 0..count {
                    let len = DragQueryFileW(hdrop, i, ptr::null_mut(), 0);
                    if len == 0 {
                        continue;
                    }
                    let mut buf = vec![0u16; (len + 1) as usize];
                    let copied = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1);
                    if copied > 0 {
                        let s = String::from_utf16_lossy(&buf[..copied as usize]);
                        let p = PathBuf::from(s);
                        if p.is_file() {
                            paths.push(p);
                        }
                    }
                }
                if !paths.is_empty() {
                    return Some(ClipboardPayload::Files(paths));
                }
            }
        }

        // 2. Screenshot / copied image as registered "PNG" format.
        let png_name: Vec<u16> = "PNG\0".encode_utf16().collect();
        let cf_png = RegisterClipboardFormatW(png_name.as_ptr());
        if cf_png != 0 && IsClipboardFormatAvailable(cf_png) != 0 {
            let handle = GetClipboardData(cf_png);
            if !handle.is_null() {
                let size = GlobalSize(handle);
                let ptr_data = GlobalLock(handle) as *const u8;
                if !ptr_data.is_null() && size > 0 {
                    let bytes = std::slice::from_raw_parts(ptr_data, size).to_vec();
                    GlobalUnlock(handle);
                    return Some(ClipboardPayload::Png(bytes));
                }
            }
        }

        // 3. Screenshot / copied image as standard Windows CF_DIB.
        if IsClipboardFormatAvailable(CF_DIB) != 0 {
            let handle = GetClipboardData(CF_DIB);
            if !handle.is_null() {
                let size = GlobalSize(handle);
                let ptr_data = GlobalLock(handle) as *const u8;
                if !ptr_data.is_null() && size >= 40 {
                    let dib = std::slice::from_raw_parts(ptr_data, size).to_vec();
                    GlobalUnlock(handle);
                    return Some(ClipboardPayload::Dib(dib));
                }
            }
        }

        None
    }
}

#[cfg(not(windows))]
pub fn read_clipboard_payload() -> Option<ClipboardPayload> {
    None
}

/// Turns a captured clipboard payload into staged temp files, encoding CF_DIB to PNG.
#[cfg(windows)]
pub fn resolve_clipboard_payload(payload: ClipboardPayload) -> Option<Vec<PathBuf>> {
    match payload {
        ClipboardPayload::Files(paths) => Some(paths),
        ClipboardPayload::Png(bytes) => save_temp_media("png", &bytes).map(|p| vec![p]),
        ClipboardPayload::Dib(dib) => encode_dib_to_png(&dib)
            .and_then(|bytes| save_temp_media("png", &bytes))
            .map(|p| vec![p]),
    }
}

#[cfg(not(windows))]
pub fn resolve_clipboard_payload(_payload: ClipboardPayload) -> Option<Vec<PathBuf>> {
    None
}

#[cfg(windows)]
fn save_temp_media(ext: &str, bytes: &[u8]) -> Option<PathBuf> {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("runagram_paste_{ts}.{ext}"));
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}

/// Minimal zero-dependency encoder from Windows 24/32-bit CF_DIB to valid RGBA PNG (stored zlib).
#[cfg(windows)]
fn encode_dib_to_png(dib: &[u8]) -> Option<Vec<u8>> {
    if dib.len() < 40 {
        return None;
    }
    let header_size = u32::from_le_bytes([dib[0], dib[1], dib[2], dib[3]]) as usize;
    let width = i32::from_le_bytes([dib[4], dib[5], dib[6], dib[7]]);
    let height_raw = i32::from_le_bytes([dib[8], dib[9], dib[10], dib[11]]);
    let bit_count = u16::from_le_bytes([dib[14], dib[15]]) as usize;
    if width <= 0 || height_raw == 0 || (bit_count != 24 && bit_count != 32) {
        return None;
    }
    let w = width as usize;
    let h = height_raw.unsigned_abs() as usize;
    let top_down = height_raw < 0;
    let compression = u32::from_le_bytes([dib[16], dib[17], dib[18], dib[19]]);
    let mask_bytes = if compression == 3 && header_size == 40 { 12 } else { 0 };
    let pixels_start = header_size + mask_bytes;
    let bpp = bit_count / 8;
    let src_stride = (w * bpp + 3) & !3;
    if dib.len() < pixels_start + src_stride * h {
        return None;
    }
    let src = &dib[pixels_start..];
    let mut raw = Vec::with_capacity((w * 4 + 1) * h);
    for y in 0..h {
        let sy = if top_down { y } else { h - 1 - y };
        let row = &src[sy * src_stride..(sy + 1) * src_stride];
        raw.push(0); // PNG filter type: None
        for x in 0..w {
            let b = row[x * bpp];
            let g = row[x * bpp + 1];
            let r = row[x * bpp + 2];
            let a = 255u8;
            raw.extend_from_slice(&[r, g, b, a]);
        }
    }

    // Wrap raw scanlines in a valid zlib stream using uncompressed DEFLATE blocks (<= 65535 bytes).
    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.extend_from_slice(&[0x78, 0x01]);
    let mut pos = 0usize;
    while pos < raw.len() {
        let chunk_len = (raw.len() - pos).min(65535);
        let is_last = pos + chunk_len == raw.len();
        zlib.push(if is_last { 0x01 } else { 0x00 });
        let len_u16 = chunk_len as u16;
        zlib.extend_from_slice(&len_u16.to_le_bytes());
        zlib.extend_from_slice(&(!len_u16).to_le_bytes());
        zlib.extend_from_slice(&raw[pos..pos + chunk_len]);
        pos += chunk_len;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut out = Vec::with_capacity(zlib.len() + 64);
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &zlib);
    write_png_chunk(&mut out, b"IEND", &[]);
    Some(out)
}

#[cfg(windows)]
fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in tag.iter().chain(data.iter()) {
        crc ^= b as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

#[cfg(windows)]
fn adler32(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}
