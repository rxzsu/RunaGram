//! Telegram Gram Wallet (`WalletTg`) validation, BIP-39 / SLIP-0010 key derivation,
//! and TON Cell/BOC Ed25519 signing for `sendTonWalletTransfer`.
//!
//! Wire format verified against `ton-blockchain/tg-wallet-contract`:
//! - `contracts/WalletTg/WalletTg.tolk`
//! - `contracts/WalletTg/messages.tolk`
//!   - `SendOneMessageRequestE` opcode: `0x63896E75`
//!   - `SignedRequest<T>`: `signature: bits512` (prepended) + `request: T`
//! - `contracts/WalletTg/storage.tolk`
//!   - default mainnet `subwalletId`: `0x7FFF7F11`
//! - `ton.org` rotation mnemonic spec:
//!   - 24 words = two 12-word BIP-39 halves; the 2nd half derives the signing key
//!     via PBKDF2-HMAC-SHA512 (2048 rounds) + SLIP-0010 Ed25519 at `m/44'/607'/0'`.

use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use hmac::{Hmac, Mac as _};
use sha2::{Digest as _, Sha256, Sha512};

pub const NANOGRAMS_PER_GRAM: i64 = 1_000_000_000;
pub const WALLET_TG_MAINNET_SUBWALLET_ID: u32 = 0x7FFF_7F11;
pub const OP_SEND_ONE_MESSAGE_E: u32 = 0x6389_6E75;
pub const DEFAULT_SEND_MODE: u8 = 3; // PAY_FEES_SEPARATELY | IGNORE_ERRORS

type HmacSha512 = Hmac<Sha512>;

/// Checks that `phrase` contains 12 or 24 lowercase ASCII words separated by whitespace.
pub fn validate_mnemonic(phrase: &str) -> Result<Vec<&str>, &'static str> {
    let words: Vec<&str> = phrase
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .map(|w| w.trim())
        .filter(|w| !w.is_empty() && !w.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .collect();
    if words.len() != 12 && words.len() != 24 {
        return Err("Seed-фраза должна содержать 12 или 24 слова");
    }
    if words
        .iter()
        .any(|w| w.len() < 3 || !w.bytes().all(|b| b.is_ascii_alphabetic()))
    {
        return Err("Seed-фраза должна содержать только латинские слова");
    }
    Ok(words)
}

/// Validates a friendly (`UQ`/`EQ`/`kQ`/`0Q`) or raw (`0:<64 hex>`) Gram/TON address.
pub fn validate_address(addr: &str) -> Result<&str, &'static str> {
    let a = addr.trim();
    if a.is_empty() {
        return Err("Укажите адрес получателя");
    }
    if let Some((wc, hex)) = a.split_once(':') {
        let valid_wc = wc == "0" || wc == "-1";
        if valid_wc && hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(a);
        }
        return Err("Некорректный raw-адрес (ожидается 0:<64 hex>)");
    }
    if (a.starts_with("UQ") || a.starts_with("EQ") || a.starts_with("kQ") || a.starts_with("0Q"))
        && a.len() == 48
        && a.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Ok(a);
    }
    Err("Некорректный адрес Gram/TON")
}

/// Decodes a friendly or raw TON address into `(workchain, hash_bytes, bounceable)`.
pub fn decode_ton_address(addr: &str) -> Result<(i8, [u8; 32], bool), &'static str> {
    let a = validate_address(addr)?;
    if let Some((wc_s, hex)) = a.split_once(':') {
        let wc: i8 = wc_s.parse().map_err(|_| "Некорректный workchain")?;
        let mut hash = [0u8; 32];
        for (i, chunk) in hex.as_bytes().as_chunks::<2>().0.iter().enumerate() {
            let pair = std::str::from_utf8(chunk).map_err(|_| "Некорректный hex")?;
            hash[i] = u8::from_str_radix(pair, 16).map_err(|_| "Некорректный hex")?;
        }
        return Ok((wc, hash, false));
    }
    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(a)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(a))
        .map_err(|_| "Не удалось декодировать адрес base64url")?;
    if decoded.len() != 36 {
        return Err("Неверная длина адреса TON");
    }
    let crc = crc16_xmodem(&decoded[..34]);
    let expected = u16::from_be_bytes([decoded[34], decoded[35]]);
    if crc != expected {
        return Err("Неверная контрольная сумма CRC16 адреса");
    }
    let tag = decoded[0];
    let bounceable = (tag & 0x40) == 0;
    let wc = decoded[1] as i8;
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&decoded[2..34]);
    Ok((wc, hash, bounceable))
}

fn crc16_xmodem(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn crc32c(data: &[u8]) -> u32 {
    let mut crc: u32 = !0;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0x82F6_3B78 & mask);
        }
    }
    !crc
}

/// Parses a decimal string (`.` or `,`) into nanograms without floating-point drift.
pub fn parse_gram_to_nanograms(input: &str) -> Result<i64, &'static str> {
    let s = input.trim().replace(',', ".");
    if s.is_empty() {
        return Err("Укажите сумму");
    }
    let (whole_s, frac_s) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s.as_str(), ""),
    };
    if whole_s.is_empty() && frac_s.is_empty() {
        return Err("Некорректная сумма");
    }
    if !whole_s.bytes().all(|b| b.is_ascii_digit()) || !frac_s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Сумма должна быть положительным числом");
    }
    if frac_s.len() > 9 {
        return Err("Не более 9 знаков после запятой");
    }
    let whole: i64 = if whole_s.is_empty() {
        0
    } else {
        whole_s.parse().map_err(|_| "Сумма слишком большая")?
    };
    let mut padded = frac_s.to_string();
    while padded.len() < 9 {
        padded.push('0');
    }
    let frac: i64 = padded.parse().map_err(|_| "Некорректная дробная часть")?;
    let total = whole
        .checked_mul(NANOGRAMS_PER_GRAM)
        .and_then(|v| v.checked_add(frac))
        .ok_or("Переполнение суммы")?;
    if total <= 0 {
        return Err("Сумма должна быть больше 0");
    }
    Ok(total)
}

/// Derives the `WalletTg` Ed25519 signing key from a 12-word BIP-39 phrase or the
/// second 12 words of a 24-word rotation mnemonic using BIP-39 (`PBKDF2-HMAC-SHA512`,
/// 2048 rounds) + SLIP-0010 `m/44'/607'/0'`.
pub fn derive_wallet_tg_signing_key(phrase: &str) -> Result<SigningKey, &'static str> {
    let words = validate_mnemonic(phrase)?;
    let signing_words = if words.len() == 24 {
        &words[12..24]
    } else {
        &words[..12]
    };
    let signing_phrase = signing_words
        .iter()
        .map(|w| w.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join(" ");
    let mut seed = [0u8; 64];
    pbkdf2::pbkdf2_hmac::<Sha512>(signing_phrase.as_bytes(), b"mnemonic", 2048, &mut seed);

    let mut mac = HmacSha512::new_from_slice(b"ed25519 seed").map_err(|_| "HMAC init failed")?;
    mac.update(&seed);
    let out = mac.finalize().into_bytes();
    let mut key = [0u8; 32];
    let mut chain = [0u8; 32];
    key.copy_from_slice(&out[..32]);
    chain.copy_from_slice(&out[32..]);

    // SLIP-0010 hardened derivation: m/44'/607'/0'
    for idx in [44u32, 607u32, 0u32] {
        let mut h = HmacSha512::new_from_slice(&chain).map_err(|_| "HMAC init failed")?;
        h.update(&[0u8]);
        h.update(&key);
        h.update(&(idx | 0x8000_0000).to_be_bytes());
        let derived = h.finalize().into_bytes();
        key.copy_from_slice(&derived[..32]);
        chain.copy_from_slice(&derived[32..]);
    }
    Ok(SigningKey::from_bytes(&key))
}

#[derive(Clone, Debug)]
struct Cell {
    bits: Vec<u8>, // packed MSB-first
    bit_len: usize,
    refs: Vec<Cell>,
}

impl Cell {
    fn descriptors(&self) -> (u8, u8) {
        let d1 = self.refs.len() as u8;
        let d2 = ((self.bit_len / 8) + self.bit_len.div_ceil(8)) as u8;
        (d1, d2)
    }

    fn padded_bytes(&self) -> Vec<u8> {
        let mut out = self.bits.clone();
        let byte_len = self.bit_len.div_ceil(8);
        out.resize(byte_len, 0);
        let rem = self.bit_len % 8;
        if rem != 0 {
            let last = out.len() - 1;
            let mask = 0xFFu8 << (8 - rem);
            out[last] &= mask;
            out[last] |= 1u8 << (7 - rem);
        }
        out
    }

    fn max_depth(&self) -> u16 {
        self.refs
            .iter()
            .map(|r| r.max_depth().saturating_add(1))
            .max()
            .unwrap_or(0)
    }

    fn repr_hash(&self) -> [u8; 32] {
        let (d1, d2) = self.descriptors();
        let mut hasher = Sha256::new();
        hasher.update([d1, d2]);
        hasher.update(self.padded_bytes());
        for r in &self.refs {
            hasher.update(r.max_depth().to_be_bytes());
        }
        for r in &self.refs {
            hasher.update(r.repr_hash());
        }
        hasher.finalize().into()
    }
}

struct CellBuilder {
    bits: Vec<u8>,
    bit_len: usize,
    refs: Vec<Cell>,
}

impl CellBuilder {
    fn new() -> Self {
        Self {
            bits: Vec::new(),
            bit_len: 0,
            refs: Vec::new(),
        }
    }

    fn store_bit(&mut self, bit: bool) -> &mut Self {
        let byte_idx = self.bit_len / 8;
        let bit_idx = 7 - (self.bit_len % 8);
        if byte_idx >= self.bits.len() {
            self.bits.push(0);
        }
        if bit {
            self.bits[byte_idx] |= 1 << bit_idx;
        }
        self.bit_len += 1;
        self
    }

    fn store_uint(&mut self, value: u128, bits: usize) -> &mut Self {
        for i in (0..bits).rev() {
            self.store_bit(((value >> i) & 1) != 0);
        }
        self
    }

    fn store_int(&mut self, value: i64, bits: usize) -> &mut Self {
        let mask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
        self.store_uint(((value as u64) & mask) as u128, bits)
    }

    fn store_bytes(&mut self, bytes: &[u8]) -> &mut Self {
        for &b in bytes {
            self.store_uint(b as u128, 8);
        }
        self
    }

    fn store_coins(&mut self, nanograms: u128) -> &mut Self {
        if nanograms == 0 {
            return self.store_uint(0, 4);
        }
        let be = nanograms.to_be_bytes();
        let first_nz = be.iter().position(|&b| b != 0).unwrap_or(be.len());
        let len = be.len() - first_nz;
        self.store_uint(len as u128, 4);
        self.store_bytes(&be[first_nz..])
    }

    fn store_ref(&mut self, cell: Cell) -> &mut Self {
        self.refs.push(cell);
        self
    }

    fn build(self) -> Cell {
        Cell {
            bits: self.bits,
            bit_len: self.bit_len,
            refs: self.refs,
        }
    }
}

/// Serializes a single-root cell tree to standard TON Bag-of-Cells (BOC) with CRC32c.
fn serialize_boc(root: &Cell) -> Vec<u8> {
    fn collect(c: &Cell, out: &mut Vec<Cell>) -> usize {
        // Simple DFS without dedup (small transfer trees have <= 3 cells).
        let idx = out.len();
        out.push(c.clone());
        idx
    }

    let mut cells: Vec<Cell> = Vec::new();
    let mut ref_indices: Vec<Vec<usize>> = Vec::new();
    let mut stack: Vec<(usize, Cell)> = Vec::new();
    let root_idx = collect(root, &mut cells);
    ref_indices.push(Vec::new());
    stack.push((root_idx, root.clone()));

    let mut i = 0;
    while i < cells.len() {
        let cur_refs = cells[i].refs.clone();
        let mut child_idxs = Vec::with_capacity(cur_refs.len());
        for r in cur_refs {
            let ci = collect(&r, &mut cells);
            ref_indices.push(Vec::new());
            child_idxs.push(ci);
        }
        ref_indices[i] = child_idxs;
        i += 1;
    }

    let num_cells = cells.len();
    let size_bytes: usize = 1; // <= 255 cells
    let mut data_buf = Vec::new();
    for (ci, cell) in cells.iter().enumerate() {
        let (d1, d2) = cell.descriptors();
        data_buf.push(d1);
        data_buf.push(d2);
        data_buf.extend_from_slice(&cell.padded_bytes());
        for &ri in &ref_indices[ci] {
            data_buf.push(ri as u8);
        }
    }
    let off_bytes: usize = if data_buf.len() <= u8::MAX as usize {
        1
    } else if data_buf.len() <= u16::MAX as usize {
        2
    } else {
        4
    };

    let mut out = Vec::new();
    out.extend_from_slice(&0xB5EE_9C72u32.to_be_bytes());
    // flags: has_idx=0, has_crc32c=1, has_cache_bits=0, flags=0, size=1
    let flags = 0x40u8 | (size_bytes as u8);
    out.push(flags);
    out.push(off_bytes as u8);
    out.push(num_cells as u8);
    out.push(1u8); // roots
    out.push(0u8); // absent
    match off_bytes {
        1 => out.push(data_buf.len() as u8),
        2 => out.extend_from_slice(&(data_buf.len() as u16).to_be_bytes()),
        _ => out.extend_from_slice(&(data_buf.len() as u32).to_be_bytes()),
    }
    out.push(root_idx as u8);
    out.extend_from_slice(&data_buf);
    let crc = crc32c(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

/// Compares the derived signing public key against the base64 `public_key` from TDLib
/// `tonWalletState`. Returns `None` if `pubkey_b64` is empty or invalid.
pub fn verify_signing_key_matches_b64(phrase: &str, pubkey_b64: &str) -> Option<bool> {
    if pubkey_b64.is_empty() {
        return None;
    }
    let expected = base64::engine::general_purpose::STANDARD
        .decode(pubkey_b64)
        .ok()?;
    if expected.len() != 32 {
        return None;
    }
    let sk = derive_wallet_tg_signing_key(phrase).ok()?;
    let vk = sk.verifying_key().to_bytes();
    Some(vk.as_slice() == expected.as_slice())
}

/// Parses `seqno` from a TON Center v2 `/api/v2/runGetMethod` JSON response.
pub fn parse_toncenter_seqno(json: &str) -> Option<u32> {
    let val: serde_json::Value = serde_json::from_str(json).ok()?;
    if val.get("ok").and_then(|v| v.as_bool()) != Some(true) {
        return None;
    }
    let hex = val
        .get("result")?
        .get("stack")?
        .as_array()?
        .first()?
        .as_array()?
        .get(1)?
        .as_str()?;
    let stripped = hex.strip_prefix("0x").or_else(|| hex.strip_prefix("0X"))?;
    u32::from_str_radix(stripped, 16).ok()
}

/// Builds and signs a `WalletTg` external-in message BOC (`ext_in_msg_info` wrapping
/// `SignedRequest<SendOneMessageRequestE>`) encoded as Base64 for `sendTonWalletTransfer`'s
/// `regular_transfer_data`.
#[allow(clippy::too_many_arguments)]
pub fn build_wallet_tg_transfer_boc(
    phrase: &str,
    from_addr: &str,
    to_addr: &str,
    amount_nanograms: i64,
    comment: &str,
    seqno: u32,
    subwallet_id: u32,
    valid_until: u32,
) -> Result<String, &'static str> {
    if amount_nanograms <= 0 {
        return Err("Сумма должна быть больше 0");
    }
    let signing_key = derive_wallet_tg_signing_key(phrase)?;
    let (wc, dest_hash, bounceable) = decode_ton_address(to_addr)?;

    // Build internal message cell (CommonMsgInfoRelaxed::int_msg_info).
    let mut msg = CellBuilder::new();
    msg.store_bit(false) // int_msg_info$0
        .store_bit(true) // ihr_disabled
        .store_bit(bounceable) // bounce
        .store_bit(false) // bounced
        .store_uint(0, 2) // src: addr_none$00
        .store_uint(0b10, 2) // dest: addr_std$10
        .store_bit(false) // anycast: nothing$0
        .store_int(wc as i64, 8)
        .store_bytes(&dest_hash)
        .store_coins(amount_nanograms as u128)
        .store_bit(false) // extra currencies: empty dict
        .store_coins(0) // ihr_fee
        .store_coins(0) // fwd_fee
        .store_uint(0, 64) // created_lt
        .store_uint(0, 32) // created_at
        .store_bit(false); // init: nothing$0

    if comment.is_empty() {
        msg.store_bit(false); // body inline empty
    } else {
        let mut body = CellBuilder::new();
        body.store_uint(0, 32); // text comment opcode
        let bytes = comment.as_bytes();
        let max_bytes = (1023 - 32) / 8;
        if bytes.len() > max_bytes {
            return Err("Комментарий слишком длинный (максимум ~123 байта)");
        }
        body.store_bytes(bytes);
        msg.store_bit(true).store_ref(body.build());
    }
    let internal_msg_cell = msg.build();

    // Build unsigned SendOneMessageRequestE body for signing.
    let mut req = CellBuilder::new();
    req.store_uint(OP_SEND_ONE_MESSAGE_E as u128, 32)
        .store_uint(subwallet_id as u128, 32)
        .store_uint(valid_until as u128, 32)
        .store_uint(seqno as u128, 32)
        .store_uint(DEFAULT_SEND_MODE as u128, 8)
        .store_ref(internal_msg_cell.clone());
    let req_hash = req.build().repr_hash();
    let signature = signing_key.sign(&req_hash);

    // Build SignedRequest<SendOneMessageRequestE> with prepended 512-bit signature.
    let mut signed = CellBuilder::new();
    signed
        .store_bytes(&signature.to_bytes())
        .store_uint(OP_SEND_ONE_MESSAGE_E as u128, 32)
        .store_uint(subwallet_id as u128, 32)
        .store_uint(valid_until as u128, 32)
        .store_uint(seqno as u128, 32)
        .store_uint(DEFAULT_SEND_MODE as u128, 8)
        .store_ref(internal_msg_cell);
    let signed_cell = signed.build();

    // Wrap in external-in message (`ext_in_msg_info$10`) as expected by TDLib `regular_transfer_data`.
    let root = if let Ok((src_wc, src_hash, _)) = decode_ton_address(from_addr) {
        let mut ext = CellBuilder::new();
        ext.store_uint(0b10, 2) // ext_in_msg_info$10
            .store_uint(0, 2) // src: addr_none$00
            .store_uint(0b10, 2) // dest: addr_std$10
            .store_bit(false) // anycast: nothing$0
            .store_int(src_wc as i64, 8)
            .store_bytes(&src_hash)
            .store_coins(0) // import_fee: 0
            .store_bit(false) // init: nothing$0
            .store_bit(true) // body: either.right$1 (ref)
            .store_ref(signed_cell);
        ext.build()
    } else {
        signed_cell
    };

    let boc = serialize_boc(&root);
    Ok(base64::engine::general_purpose::STANDARD.encode(boc))
}

pub const DEFAULT_SUBWALLET_ID: u32 = 0x7FFF_7F11;

/// Decodes a standard serialized TON Bag-of-Cells (magic `0xB5EE9C72`) and returns its root cell.
fn deserialize_boc_root(boc: &[u8]) -> Result<Cell, &'static str> {
    if boc.len() < 5 {
        return Err("BOC слишком короткий");
    }
    let magic = u32::from_be_bytes([boc[0], boc[1], boc[2], boc[3]]);
    if magic != 0xB5EE_9C72 {
        return Err("Неподдерживаемый формат BOC");
    }
    let flags = boc[4];
    let has_idx = (flags & 0x80) != 0;
    let has_crc32c = (flags & 0x40) != 0;
    let size = (flags & 0x07) as usize;
    if size == 0 || size > 4 {
        return Err("Некорректный размер индекса BOC");
    }
    if boc.len() < 6 {
        return Err("BOC обрезан");
    }
    let off_bytes = boc[5] as usize;
    if off_bytes == 0 || off_bytes > 8 {
        return Err("Некорректный off_bytes в BOC");
    }
    let read_be = |slice: &[u8]| -> usize {
        let mut v = 0usize;
        for &b in slice {
            v = (v << 8) | (b as usize);
        }
        v
    };
    let mut pos = 6;
    if pos + size * 3 + off_bytes > boc.len() {
        return Err("Заголовок BOC обрезан");
    }
    let cell_count = read_be(&boc[pos..pos + size]);
    pos += size;
    let root_count = read_be(&boc[pos..pos + size]);
    pos += size;
    let _absent = read_be(&boc[pos..pos + size]);
    pos += size;
    let tot_cells_size = read_be(&boc[pos..pos + off_bytes]);
    pos += off_bytes;
    if cell_count == 0 || root_count == 0 {
        return Err("BOC не содержит ячеек");
    }
    let root_idx = if pos + root_count * size <= boc.len() {
        read_be(&boc[pos..pos + size])
    } else {
        return Err("Список корней BOC обрезан");
    };
    pos += root_count * size;
    if has_idx {
        pos += cell_count * off_bytes;
    }
    let data_end = pos + tot_cells_size;
    if data_end > boc.len() {
        return Err("Данные ячеек BOC обрезаны");
    }
    if has_crc32c && data_end + 4 > boc.len() {
        return Err("CRC32c BOC отсутствует");
    }
    let cells_data = &boc[pos..data_end];
    let mut cursor = 0usize;
    let mut raw_cells: Vec<(Vec<u8>, usize, Vec<usize>)> = Vec::with_capacity(cell_count);
    for _ in 0..cell_count {
        if cursor + 2 > cells_data.len() {
            return Err("Дескриптор ячейки BOC обрезан");
        }
        let d1 = cells_data[cursor];
        let d2 = cells_data[cursor + 1];
        cursor += 2;
        if (d1 & 0x08) != 0 {
            return Err("Exotic-ячейки BOC не поддерживаются");
        }
        let refs_cnt = (d1 & 0x07) as usize;
        let data_len = ((d2 >> 1) + (d2 & 1)) as usize;
        if cursor + data_len + refs_cnt * size > cells_data.len() {
            return Err("Тело ячейки BOC обрезано");
        }
        let mut bytes = cells_data[cursor..cursor + data_len].to_vec();
        cursor += data_len;
        let bit_len = if (d2 & 1) == 0 {
            data_len * 8
        } else if let Some(&last) = bytes.last() {
            let mut trailing = 0usize;
            for i in 0..8 {
                if (last & (1 << i)) != 0 {
                    trailing = i + 1;
                    break;
                }
            }
            if trailing == 0 {
                return Err("Некорректный completion tag в BOC");
            }
            let bits = data_len * 8 - trailing;
            // Clear completion tag bit so Cell matches CellBuilder packing.
            let clear_bit = 1u8 << (trailing - 1);
            if let Some(l) = bytes.last_mut() {
                *l &= !clear_bit;
            }
            bits
        } else {
            0
        };
        let mut refs = Vec::with_capacity(refs_cnt);
        for _ in 0..refs_cnt {
            refs.push(read_be(&cells_data[cursor..cursor + size]));
            cursor += size;
        }
        raw_cells.push((bytes, bit_len, refs));
    }

    // Build Cell tree bottom-up from topological order.
    let mut built: Vec<Option<Cell>> = vec![None; cell_count];
    for i in (0..cell_count).rev() {
        let (bits, bit_len, ref_ids) = &raw_cells[i];
        let mut refs = Vec::with_capacity(ref_ids.len());
        for &rid in ref_ids {
            if rid >= cell_count {
                return Err("Неверный индекс ссылки в BOC");
            }
            let c = built[rid]
                .clone()
                .ok_or("Нарушен топологический порядок BOC")?;
            refs.push(c);
        }
        built[i] = Some(Cell {
            bits: bits.clone(),
            bit_len: *bit_len,
            refs,
        });
    }
    built
        .get(root_idx)
        .and_then(|c| c.clone())
        .ok_or("Корневая ячейка BOC не найдена")
}

/// Builds and signs a `WalletTg` external-in message BOC (`ext_in_msg_info` wrapping
/// `SignedRequest<SendOneMessageRequestE>`) with an arbitrary Base64-encoded BOC payload
/// (used for on-chain Fragment / fixed-price NFT gift purchases via `sendTonWalletTransaction`).
#[allow(clippy::too_many_arguments)]
pub fn build_wallet_tg_raw_message_boc(
    phrase: &str,
    from_addr: &str,
    to_addr: &str,
    amount_nanograms: i64,
    payload_b64: &str,
    send_mode: u8,
    seqno: u32,
    subwallet_id: u32,
    valid_until: u32,
) -> Result<String, &'static str> {
    if amount_nanograms <= 0 {
        return Err("Сумма должна быть больше 0");
    }
    let signing_key = derive_wallet_tg_signing_key(phrase)?;
    let (wc, dest_hash, bounceable) = decode_ton_address(to_addr)?;

    let body_cell = if payload_b64.trim().is_empty() {
        None
    } else {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(payload_b64.trim())
            .map_err(|_| "Некорректный Base64 payload")?;
        if raw.starts_with(&[0xB5, 0xEE, 0x9C, 0x72]) {
            Some(deserialize_boc_root(&raw)?)
        } else if raw.len() <= 127 {
            let mut b = CellBuilder::new();
            b.store_bytes(&raw);
            Some(b.build())
        } else {
            return Err("Payload превышает размер одной ячейки и не является BOC");
        }
    };

    let mut msg = CellBuilder::new();
    msg.store_bit(false) // int_msg_info$0
        .store_bit(true) // ihr_disabled
        .store_bit(bounceable) // bounce
        .store_bit(false) // bounced
        .store_uint(0, 2) // src: addr_none$00
        .store_uint(0b10, 2) // dest: addr_std$10
        .store_bit(false) // anycast: nothing$0
        .store_int(wc as i64, 8)
        .store_bytes(&dest_hash)
        .store_coins(amount_nanograms as u128)
        .store_bit(false) // extra currencies: empty dict
        .store_coins(0) // ihr_fee
        .store_coins(0) // fwd_fee
        .store_uint(0, 64) // created_lt
        .store_uint(0, 32) // created_at
        .store_bit(false); // init: nothing$0

    if let Some(body) = body_cell {
        msg.store_bit(true).store_ref(body);
    } else {
        msg.store_bit(false);
    }
    let internal_msg_cell = msg.build();

    let mut req = CellBuilder::new();
    req.store_uint(OP_SEND_ONE_MESSAGE_E as u128, 32)
        .store_uint(subwallet_id as u128, 32)
        .store_uint(valid_until as u128, 32)
        .store_uint(seqno as u128, 32)
        .store_uint(send_mode as u128, 8)
        .store_ref(internal_msg_cell.clone());
    let req_hash = req.build().repr_hash();
    let signature = signing_key.sign(&req_hash);

    let mut signed = CellBuilder::new();
    signed
        .store_bytes(&signature.to_bytes())
        .store_uint(OP_SEND_ONE_MESSAGE_E as u128, 32)
        .store_uint(subwallet_id as u128, 32)
        .store_uint(valid_until as u128, 32)
        .store_uint(seqno as u128, 32)
        .store_uint(send_mode as u128, 8)
        .store_ref(internal_msg_cell);
    let signed_cell = signed.build();

    let root = if let Ok((src_wc, src_hash, _)) = decode_ton_address(from_addr) {
        let mut ext = CellBuilder::new();
        ext.store_uint(0b10, 2)
            .store_uint(0, 2)
            .store_uint(0b10, 2)
            .store_bit(false)
            .store_int(src_wc as i64, 8)
            .store_bytes(&src_hash)
            .store_coins(0)
            .store_bit(false)
            .store_bit(true)
            .store_ref(signed_cell);
        ext.build()
    } else {
        signed_cell
    };

    let boc = serialize_boc(&root);
    Ok(base64::engine::general_purpose::STANDARD.encode(boc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gram_amounts() {
        assert_eq!(parse_gram_to_nanograms("0.1"), Ok(100_000_000));
        assert_eq!(parse_gram_to_nanograms("1,25"), Ok(1_250_000_000));
        assert_eq!(parse_gram_to_nanograms("0.000000001"), Ok(1));
        assert!(parse_gram_to_nanograms("0").is_err());
        assert!(parse_gram_to_nanograms("-1").is_err());
    }

    #[test]
    fn validates_and_decodes_addresses() {
        let addr = "UQBNpaEG3m2qLtpqARd7KGfdA0crnRPKgLN2yyP8aP53EGEI";
        assert!(validate_address(addr).is_ok());
        let (wc, hash, bounceable) = decode_ton_address(addr).unwrap();
        assert_eq!(wc, 0);
        assert_eq!(hash.len(), 32);
        assert!(!bounceable);
        assert!(validate_address("bad-addr").is_err());
    }

    #[test]
    fn validates_mnemonic() {
        let p24 = std::iter::repeat_n("apple", 24).collect::<Vec<_>>().join(" ");
        let p12 = std::iter::repeat_n("apple", 12).collect::<Vec<_>>().join(" ");
        assert_eq!(validate_mnemonic(&p24).unwrap().len(), 24);
        assert_eq!(validate_mnemonic(&p12).unwrap().len(), 12);
        assert!(validate_mnemonic("too short").is_err());
    }

    #[test]
    fn builds_signed_wallet_tg_boc() {
        let phrase = std::iter::repeat_n("apple", 24).collect::<Vec<_>>().join(" ");
        let b64 = build_wallet_tg_transfer_boc(
            &phrase,
            "UQBNpaEG3m2qLtpqARd7KGfdA0crnRPKgLN2yyP8aP53EGEI",
            "UQBNpaEG3m2qLtpqARd7KGfdA0crnRPKgLN2yyP8aP53EGEI",
            100_000_000,
            "hi",
            0,
            WALLET_TG_MAINNET_SUBWALLET_ID,
            1_800_000_000,
        )
        .unwrap();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&b64)
            .unwrap();
        assert_eq!(&bytes[..4], &0xB5EE_9C72u32.to_be_bytes());
        // Verify trailing CRC32c
        let (payload, tail) = bytes.split_at(bytes.len() - 4);
        assert_eq!(crc32c(payload).to_le_bytes(), tail);
    }

    #[test]
    fn parses_toncenter_seqno_json() {
        let j = r#"{"ok":true,"result":{"stack":[["num","0x11"]],"exit_code":0}}"#;
        assert_eq!(parse_toncenter_seqno(j), Some(17));
        assert_eq!(parse_toncenter_seqno(r#"{"ok":false}"#), None);
    }

    #[test]
    fn boc_roundtrip_and_raw_message_signing() {
        let mut child = CellBuilder::new();
        child.store_uint(0xDEAD_BEEF, 32).store_bytes(b"nft");
        let child_cell = child.build();
        let mut root = CellBuilder::new();
        root.store_uint(0x1234, 16).store_ref(child_cell);
        let root_cell = root.build();
        let expected_hash = root_cell.repr_hash();

        let boc = serialize_boc(&root_cell);
        let decoded = deserialize_boc_root(&boc).expect("deserialize_boc_root");
        assert_eq!(decoded.repr_hash(), expected_hash);

        let payload_b64 = base64::engine::general_purpose::STANDARD.encode(&boc);
        let phrase = std::iter::repeat_n("apple", 12).collect::<Vec<_>>().join(" ");
        let addr = "UQBNpaEG3m2qLtpqARd7KGfdA0crnRPKgLN2yyP8aP53EGEI";
        let signed = build_wallet_tg_raw_message_boc(
            &phrase,
            addr,
            addr,
            100_000_000,
            &payload_b64,
            DEFAULT_SEND_MODE,
            1,
            WALLET_TG_MAINNET_SUBWALLET_ID,
            1_800_000_000,
        )
        .expect("build_wallet_tg_raw_message_boc");
        let signed_bytes = base64::engine::general_purpose::STANDARD
            .decode(signed)
            .expect("valid base64");
        assert!(signed_bytes.starts_with(&[0xB5, 0xEE, 0x9C, 0x72]));
    }
}
