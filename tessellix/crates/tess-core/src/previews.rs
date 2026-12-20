//! Disk-L2 canonical-raster preview store (FINDINGS F2+F3, phase 1).
//!
//! One canonical render per `(tiling id, effective params, effective
//! preview mode)` at a fixed canonical quality — a [`CANON_SIZE`]²
//! index raster over a canonical world window — stored as a small
//! indexed-color PNG under `previews/` in the repository. Front ends
//! downscale the canonical raster to their own card size at runtime
//! instead of regenerating, so the first paint of a tab (or of the
//! whole app) becomes a disk read rather than a screenful of
//! synchronous generations.
//!
//! # Canonical window geometry
//!
//! Every preview consumer derives its world window with
//! [`crate::app::preview_window`] from the same ±10-unit probe facts
//! (`periodic`, `mean_tile_side`) at its own pixel aspect `a = w/h`.
//! `preview_window` keeps the tight dimension at `half` and stretches
//! the other, so the consumer window for aspect `a` is
//!
//! ```text
//! a >= 1:  [-half*a, half*a] x [-half, half]
//! a <  1:  [-half, half] x [-half/a, half/a]
//! ```
//!
//! — always origin-centered. The canonical window is the square
//! `[-2*half, 2*half]²`, the minimal square containing every consumer
//! law window with aspect in [`ASPECT_MIN`]..[`ASPECT_MAX`]: each
//! consumer window is an origin-centered sub-rectangle of it, so a
//! consumer downscales by cropping the canonical raster to its own
//! law window (computed from the stored `half`, no probe, no
//! generation) and area-averaging. Aspects outside the covered range
//! (or a shrunken canonical window, see below) do not fit and the
//! consumer falls back to live generation unchanged.
//!
//! The stored window may be *smaller* than the ideal square when the
//! shrink-and-retry loop had to shrink it (generation refusal): the
//! shrink scales both halves uniformly, so the containment test
//! consumer-side simply fails and the front end regenerates live.
//!
//! # Index space (front-end neutral)
//!
//! The canonical raster stores the shared rasterizer's *class index*
//! (the pre-palette space: `color_index(mode, tile)` values 0..=8,
//! identity palette of 9) plus the [`BORDER`]/[`GAP`] sentinels —
//! exactly the space [`crate::raster::raster`] emits when handed the
//! identity palette. Each front end maps indices through its own
//! ramp: the TUI through its 256-cube ramp tables, the GUI through
//! [`crate::paint`]'s ramps (the same mapping its card textures
//! already apply). The PNG's PLTE carries the mode's ramp colors so
//! the checked-in files are human-viewable, and 254/255 carry the
//! background/grout colors.
//!
//! # Staleness law
//!
//! Every file embeds [`PREVIEW_VERSION`] plus the full identity of
//! the render — tiling id, effective `params_key`, effective mode
//! label, canonical size — as PNG `tEXt` metadata. A store read
//! validates all of it; any mismatch (including a version written by
//! older producing code) is a miss, and `tess-tui warm` re-renders
//! and overwrites in place (no orphaned files). Bump
//! [`PREVIEW_VERSION`] whenever the *file-format* of the store changes:
//! the PNG encoder, the `tEXt` metadata layout, the canonical window
//! derivation, or the downscale rule.
//!
//! The *render law* — the producing code that turns a tiling + params
//! into the canonical raster — is covered by the file-name key, not
//! by a version bump: [`RENDER_LAW_VERSION`] is a compile-time FNV-1a-64
//! over the paint/raster/store sources, folded into the `hex8` segment
//! of every file name (see [`params_segment`]). Any edit to
//! `paint.rs`, `raster.rs` or `previews.rs` — including whitespace —
//! changes the segment, so a file written under an older render law
//! is no longer found by [`PreviewStore::load`] and `warm` re-renders
//! it. `tess-tui warm` prunes the now-orphaned old-key files in the
//! same run, so the store stays exactly the warm output.
//!
//! # Disk layout
//!
//! ```text
//! previews/(id)_p<hex8>_(mode).png
//! ```
//!
//! where `hex8` is the first 8 hex digits of the FNV-1a-64 of the
//! params key with the render law folded in (see [`params_segment`]).
//!
//! The file name is a *locator*; the `tEXt` metadata is the identity.
//! `previews/` resolution order (first hit wins):
//! `$TESS_PREVIEWS_DIR`, a `previews/` directory at or above the
//! current directory (the repo checkout — the checked-in store), then
//! `$XDG_CACHE_HOME/tessellix/previews` (else `~/.cache/...`) for
//! installed binaries that are not inside a checkout. Unwritable or
//! absent store → callers degrade to live generation.

use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use crate::app::{generate_preview_window, preview_probe_window};
use crate::geometry::{BBox, Vec2};
use crate::paint;
use crate::raster::{self, Raster, BORDER, GAP, OUTLINE};
use crate::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use crate::tiling::Tiling;
use crate::view::ColorMode;

/// Store format / producing-law version. Bump on any change to the
/// render pipeline behind these files (see the staleness law in the
/// module docs); `warm` re-renders every mismatching file.
pub const PREVIEW_VERSION: u32 = 1;

/// Canonical raster edge in pixels (square canvas).
pub const CANON_SIZE: u32 = 480;

/// Consumer aspects the canonical window covers: the canonical square
/// `[-2*half, 2*half]²` contains the law window of every aspect in
/// this range, so those consumers can crop-and-downscale; anything
/// outside falls back to live generation.
pub const ASPECT_MIN: f64 = 0.5;
pub const ASPECT_MAX: f64 = 2.0;

/// Per-card warm cost cap (seconds of wall time). A card whose
/// canonical render exceeds the cap is excluded from check-in and
/// listed by `tess-tui warm` (the front ends live-render it).
pub const WARM_CARD_CAP_SECS: f64 = 30.0;

// ── FNV-1a-64 (house hash style) ────────────────────────────────────

/// FNV-1a-64 — the house hash for cache-key filename segments.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Const-compatible FNV-1a-64 (same constants as [`fnv1a64`]) — used
/// only at compile time to derive [`RENDER_LAW_VERSION`].
const fn fnv1a64_const(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut i: usize = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x100000001b3);
        i += 1;
    }
    h
}

/// The render law itself, as a compile-time hash.
///
/// Folded into the file-name key ([`params_segment`]) so ANY change to
/// the producing code auto-invalidates the store: a PNG written under
/// an older law lands at a stale file name, [`PreviewStore::load`]
/// cannot find it, and `tess-tui warm` re-renders it. Kept deliberately
/// broad (the exact three files the store's produce path covers) so
/// an accidental partial-law bump (e.g. one of the ramps going stale)
/// cannot pass a stale-store check.
pub const RENDER_LAW_VERSION: u64 = fnv1a64_const(concat!(
    include_str!("paint.rs"),
    include_str!("raster.rs"),
    include_str!("previews.rs"),
).as_bytes());

// ── Mode → ramp (single source: `paint::palette_for`) ───────────────

/// The paint ramp a front end maps class indices through in `mode`.
/// Review R4: this delegates to [`paint::palette_for`] — the single
/// mode → ramp table — so the store's PNG palette, the GUI card path
/// (live and store) and the TUI ramp tables can never drift onto
/// different ramps. Kept as its own name because the consumers are
/// front ends asking "what ramp does this mode paint with".
pub fn ramp_for_mode(mode: ColorMode) -> &'static [u32] {
    paint::palette_for(mode)
}

// ── CRC-32 (ISO 3309, PNG) / Adler-32 (zlib) ────────────────────────

fn crc32(data: &[u8]) -> u32 {
    // Table-less bitwise CRC (small, plenty fast for ~200 kB files).
    let mut crc: u32 = !0;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB88320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

// ── Deflate: fixed-Huffman encoder + stored/fixed reader ────────────
//
// The writer emits BTYPE=01 blocks (fixed Huffman) with greedy LZ77
// matching over a 32 KiB window. The reader accepts BTYPE=00 (stored)
// and BTYPE=01; BTYPE=10 (dynamic Huffman) is rejected as foreign —
// only this module's own writer produces checked-in files, so the
// round-trip closure holds, and any externally re-encoded file is
// treated as corrupt → miss → re-warmed.

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

/// MSB-first bit writer with LSB-first byte packing (DEFLATE order).
struct BitWriter {
    out: Vec<u8>,
    bit: u32,
    acc: u8,
}

impl BitWriter {
    fn new() -> Self {
        Self { out: Vec::new(), bit: 0, acc: 0 }
    }
    /// Write `n` bits of `value`, LSB first (DEFLATE's extra-bit and
    /// header order).
    fn bits(&mut self, value: u32, n: u32) {
        for i in 0..n {
            let b = ((value >> i) & 1) as u8;
            self.acc |= b << self.bit;
            self.bit += 1;
            if self.bit == 8 {
                self.out.push(self.acc);
                self.acc = 0;
                self.bit = 0;
            }
        }
    }
    /// Write a Huffman code MSB first (DEFLATE codes are packed
    /// most-significant-bit first).
    fn code(&mut self, value: u32, n: u32) {
        for i in (0..n).rev() {
            let b = ((value >> i) & 1) as u8;
            self.acc |= b << self.bit;
            self.bit += 1;
            if self.bit == 8 {
                self.out.push(self.acc);
                self.acc = 0;
                self.bit = 0;
            }
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.bit > 0 {
            self.out.push(self.acc);
        }
        self.out
    }
}

fn fixed_lit_code(sym: u16) -> (u32, u32) {
    match sym {
        0..=143 => (0x30 + sym as u32, 8),
        144..=255 => (0x190 + (sym as u32 - 144), 9),
        256..=279 => (sym as u32 - 256, 7),
        _ => (0xC0 + (sym as u32 - 280), 8),
    }
}

fn length_symbol(len: u16) -> (u16, u32, u32) {
    // Returns (symbol, extra bits value, extra bit count).
    let mut i = 28;
    while LENGTH_BASE[i] > len {
        i -= 1;
    }
    (257 + i as u16, (len - LENGTH_BASE[i]) as u32, LENGTH_EXTRA[i] as u32)
}

fn dist_symbol(dist: u16) -> (u16, u32, u32) {
    let mut i = 29;
    while DIST_BASE[i] > dist {
        i -= 1;
    }
    (i as u16, (dist - DIST_BASE[i]) as u32, DIST_EXTRA[i] as u32)
}

/// DEFLATE the input with fixed-Huffman blocks + greedy LZ77.
fn deflate_fixed(data: &[u8]) -> Vec<u8> {
    // Hash chain over 3-byte sequences.
    const HASH_BITS: u32 = 15;
    const HASH_SIZE: usize = 1 << HASH_BITS;
    const MAX_CHAIN: usize = 128;
    const WINDOW: usize = 32768;
    const NO_POS: u32 = u32::MAX;

    let hash = |d: &[u8], i: usize| -> usize {
        let v = (d[i] as u32) | ((d[i + 1] as u32) << 8) | ((d[i + 2] as u32) << 16);
        ((v.wrapping_mul(0x9E3779B1)) >> (32 - HASH_BITS)) as usize & (HASH_SIZE - 1)
    };
    let mut head = vec![NO_POS; HASH_SIZE];
    let mut prev = vec![NO_POS; data.len().max(1)];

    let mut bw = BitWriter::new();
    bw.bits(1, 1); // BFINAL
    bw.bits(1, 2); // BTYPE=01 fixed

    let mut i = 0usize;
    while i < data.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if i + 3 <= data.len() {
            let h = hash(data, i);
            let mut cand = head[h];
            let mut chain = 0usize;
            let max_len = (data.len() - i).min(258);
            while cand != NO_POS && chain < MAX_CHAIN {
                let c = cand as usize;
                if i - c > WINDOW {
                    break;
                }
                let mut l = 0usize;
                while l < max_len && data[c + l] == data[i + l] {
                    l += 1;
                }
                if l > best_len {
                    best_len = l;
                    best_dist = i - c;
                    if l == max_len {
                        break;
                    }
                }
                cand = prev[c];
                chain += 1;
            }
        }
        if best_len >= 3 {
            let (lsym, lextra, lbits) = length_symbol(best_len as u16);
            let (dsym, dextra, dbits) = dist_symbol(best_dist as u16);
            let (code, n) = fixed_lit_code(lsym);
            bw.code(code, n);
            if lbits > 0 {
                bw.bits(lextra, lbits);
            }
            let (dcode, dn) = (dsym as u32, 5);
            bw.code(dcode, dn);
            if dbits > 0 {
                bw.bits(dextra, dbits);
            }
            // Insert hash entries for the matched span.
            let end = i + best_len;
            while i < end {
                if i + 3 <= data.len() {
                    let h = hash(data, i);
                    prev[i] = head[h];
                    head[h] = i as u32;
                }
                i += 1;
            }
        } else {
            let (code, n) = fixed_lit_code(data[i] as u16);
            bw.code(code, n);
            if i + 3 <= data.len() {
                let h = hash(data, i);
                prev[i] = head[h];
                head[h] = i as u32;
            }
            i += 1;
        }
    }
    let (code, n) = fixed_lit_code(256);
    bw.code(code, n); // end of block
    bw.finish()
}

/// Raw DEFLATE error type for the reader.
#[derive(Debug)]
struct InflateErr;

type InflateResult<T> = Result<T, InflateErr>;

/// LSB-first bit reader.
struct BitReader<'a> {
    d: &'a [u8],
    pos: usize,
    bit: u32,
}

impl<'a> BitReader<'a> {
    fn new(d: &'a [u8]) -> Self {
        Self { d, pos: 0, bit: 0 }
    }
    fn bits(&mut self, n: u32) -> InflateResult<u32> {
        let mut v = 0u32;
        for i in 0..n {
            if self.pos >= self.d.len() {
                return Err(InflateErr);
            }
            let b = (self.d[self.pos] >> self.bit) & 1;
            v |= (b as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        Ok(v)
    }
    /// Read a Huffman code MSB first using a canonical decode table.
    fn code(&mut self, counts: &[u16; 16], symbols: &[u16]) -> InflateResult<u16> {
        let mut c = 0i32;
        let mut first = 0i32;
        let mut index = 0usize;
        for len in 1..=15usize {
            c |= self.bits(1)? as i32;
            let count = counts[len] as i32;
            if c - first < count {
                return Ok(symbols[index + (c - first) as usize]);
            }
            index += count as usize;
            first = (first + count) << 1;
            c <<= 1;
        }
        Err(InflateErr)
    }
}

/// Build a canonical Huffman decode table from per-length counts.
/// Returns `Err` if the counts are empty (used for the all-zero
/// distance table, which is legal in fixed blocks we never emit but
/// guard anyway).
fn huffman_table(lengths: &[u8]) -> InflateResult<([u16; 16], Vec<u16>)> {
    let mut counts = [0u16; 16];
    for &l in lengths {
        counts[l as usize] += 1;
    }
    counts[0] = 0;
    let mut offs = [0u16; 16];
    for len in 1..15usize {
        offs[len + 1] = offs[len] + counts[len];
    }
    let mut symbols = vec![0u16; lengths.iter().filter(|&&l| l != 0).count()];
    let mut next = offs;
    for (sym, &l) in lengths.iter().enumerate() {
        if l != 0 {
            symbols[next[l as usize] as usize] = sym as u16;
            next[l as usize] += 1;
        }
    }
    Ok((counts, symbols))
}

const FIXED_LIT_LENGTHS: [u8; 288] = {
    let mut l = [0u8; 288];
    let mut i = 0;
    while i < 288 {
        l[i] = if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 };
        i += 1;
    }
    l
};
const FIXED_DIST_LENGTHS: [u8; 30] = [5u8; 30];

/// Inflate a raw DEFLATE stream (stored + fixed-Huffman blocks).
fn inflate(data: &[u8], out: &mut Vec<u8>) -> InflateResult<()> {
    let mut br = BitReader::new(data);
    loop {
        let bfinal = br.bits(1)?;
        let btype = br.bits(2)?;
        match btype {
            0 => {
                // Stored: skip to byte boundary, LEN/NLEN, raw bytes.
                if br.bit > 0 {
                    br.pos += 1;
                    br.bit = 0;
                }
                if br.pos + 4 > br.d.len() {
                    return Err(InflateErr);
                }
                let len = u16::from_le_bytes([br.d[br.pos], br.d[br.pos + 1]]) as usize;
                let nlen = u16::from_le_bytes([br.d[br.pos + 2], br.d[br.pos + 3]]) as usize;
                if len != (!nlen & 0xFFFF) {
                    return Err(InflateErr);
                }
                br.pos += 4;
                if br.pos + len > br.d.len() {
                    return Err(InflateErr);
                }
                out.extend_from_slice(&br.d[br.pos..br.pos + len]);
                br.pos += len;
            }
            1 => {
                let (lc, ls) = huffman_table(&FIXED_LIT_LENGTHS).map_err(|_| InflateErr)?;
                let (dc, ds) = huffman_table(&FIXED_DIST_LENGTHS).map_err(|_| InflateErr)?;
                inflate_block(&mut br, &lc, &ls, &dc, &ds, out)?;
            }
            _ => return Err(InflateErr), // dynamic (10) / reserved (11): foreign
        }
        if bfinal == 1 {
            return Ok(());
        }
    }
}

fn inflate_block(
    br: &mut BitReader<'_>,
    lc: &[u16; 16],
    ls: &[u16],
    dc: &[u16; 16],
    ds: &[u16],
    out: &mut Vec<u8>,
) -> InflateResult<()> {
    loop {
        let sym = br.code(lc, ls)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            _ => {
                let li = (sym - 257) as usize;
                if li >= 29 {
                    return Err(InflateErr);
                }
                let len =
                    LENGTH_BASE[li] as usize + br.bits(LENGTH_EXTRA[li] as u32)? as usize;
                let dsym = br.code(dc, ds)? as usize;
                if dsym >= 30 {
                    return Err(InflateErr);
                }
                let dist = DIST_BASE[dsym] as usize + br.bits(DIST_EXTRA[dsym] as u32)? as usize;
                if dist > out.len() {
                    return Err(InflateErr);
                }
                let start = out.len() - dist;
                for k in 0..len {
                    let b = out[start + k];
                    out.push(b);
                }
            }
        }
    }
}

/// zlib-wrap `raw` (header + deflate + adler32).
fn zlib_compress(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() / 2 + 64);
    out.push(0x78);
    out.push(0x01); // CM=8, 32K window, check = (0x78*256 + 0x01) % 31 == 0
    out.extend_from_slice(&deflate_fixed(raw));
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// Reverse [`zlib_compress`]. Verifies the adler32 checksum.
fn zlib_decompress(data: &[u8]) -> InflateResult<Vec<u8>> {
    if data.len() < 6 || data[0] & 0x0F != 8 || ((data[0] as u16) * 256 + data[1] as u16) % 31 != 0 {
        return Err(InflateErr);
    }
    let mut out = Vec::new();
    inflate(&data[2..data.len() - 4], &mut out)?;
    let expect = u32::from_be_bytes([
        data[data.len() - 4],
        data[data.len() - 3],
        data[data.len() - 2],
        data[data.len() - 1],
    ]);
    if adler32(&out) != expect {
        return Err(InflateErr);
    }
    Ok(out)
}

// ── PNG (8-bit indexed, color type 3) ───────────────────────────────

struct PngImage {
    w: u32,
    h: u32,
    /// RGBA palette entries in index order (index → color).
    palette: Vec<(u8, u8, u8)>,
    /// `pixels[y * w + x]` = palette index, `y = 0` is the TOP row
    /// (screen orientation, matching [`Raster::at`]).
    pixels: Vec<u8>,
    text: Vec<(String, String)>,
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let mut crc_input = Vec::with_capacity(4 + body.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(body);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

fn png_encode(img: &PngImage) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&img.w.to_be_bytes());
    ihdr.extend_from_slice(&img.h.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(3); // color type: indexed
    ihdr.push(0); // compression
    ihdr.push(0); // filter method
    ihdr.push(0); // interlace
    png_chunk(&mut out, b"IHDR", &ihdr);
    let mut plte = Vec::with_capacity(img.palette.len() * 3);
    for (r, g, b) in &img.palette {
        plte.push(*r);
        plte.push(*g);
        plte.push(*b);
    }
    png_chunk(&mut out, b"PLTE", &plte);
    for (kw, v) in &img.text {
        let mut body = kw.as_bytes().to_vec();
        body.push(0);
        body.extend_from_slice(v.as_bytes());
        png_chunk(&mut out, b"tEXt", &body);
    }
    // Filtered scanlines: row 0 filter None, rows > 0 filter Up (each
    // byte becomes byte(row) - byte(above)); long zero runs then
    // compress as LZ77 matches.
    let w = img.w as usize;
    let mut raw = Vec::with_capacity((w + 1) * img.h as usize);
    for y in 0..img.h as usize {
        let row = &img.pixels[y * w..(y + 1) * w];
        if y == 0 {
            raw.push(0u8);
            raw.extend_from_slice(row);
        } else {
            let above = &img.pixels[(y - 1) * w..y * w];
            raw.push(2u8);
            for x in 0..w {
                raw.push(row[x].wrapping_sub(above[x]));
            }
        }
    }
    png_chunk(&mut out, b"IDAT", &zlib_compress(&raw));
    png_chunk(&mut out, b"IEND", &[]);
    out
}

#[derive(Debug)]
struct PngDecodeErr;

type PngResult<T> = Result<T, PngDecodeErr>;

fn png_decode(bytes: &[u8]) -> PngResult<PngImage> {
    const SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if bytes.len() < 8 || bytes[..8] != SIG {
        return Err(PngDecodeErr);
    }
    let mut pos = 8usize;
    let (mut w, mut h) = (0u32, 0u32);
    let mut palette: Vec<(u8, u8, u8)> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    let mut text: Vec<(String, String)> = Vec::new();
    let mut seen_ihdr = false;
    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let body_start = pos + 8;
        let body_end = body_start.checked_add(len).ok_or(PngDecodeErr)?;
        if body_end + 4 > bytes.len() {
            return Err(PngDecodeErr);
        }
        let body = &bytes[body_start..body_end];
        let mut crc_input = Vec::with_capacity(4 + len);
        crc_input.extend_from_slice(kind);
        crc_input.extend_from_slice(body);
        if crc32(&crc_input) != u32::from_be_bytes([
            bytes[body_end],
            bytes[body_end + 1],
            bytes[body_end + 2],
            bytes[body_end + 3],
        ]) {
            return Err(PngDecodeErr);
        }
        match kind {
            b"IHDR" => {
                // IHDR: width(4) height(4) bit-depth(1) color-type(1)
                // compression(1) filter(1) interlace(1).
                if len != 13 || body[8] != 8 || body[9] != 3 {
                    return Err(PngDecodeErr);
                }
                w = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
                h = u32::from_be_bytes([body[4], body[5], body[6], body[7]]);
                seen_ihdr = true;
            }
            b"PLTE" => {
                palette = body.chunks_exact(3).map(|c| (c[0], c[1], c[2])).collect();
            }
            b"tEXt" => {
                if let Some(z) = body.iter().position(|&b| b == 0) {
                    text.push((
                        String::from_utf8_lossy(&body[..z]).into_owned(),
                        String::from_utf8_lossy(&body[z + 1..]).into_owned(),
                    ));
                }
            }
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {} // unknown ancillary chunk: skip
        }
        pos = body_end + 4;
    }
    if !seen_ihdr || palette.is_empty() || idat.is_empty() {
        return Err(PngDecodeErr);
    }
    let raw = zlib_decompress(&idat).map_err(|_| PngDecodeErr)?;
    let wusize = w as usize;
    if raw.len() < h as usize * (wusize + 1) {
        return Err(PngDecodeErr);
    }
    // Un-filter (None + Up only; any other filter type is foreign to
    // our writer and rejected).
    let mut pixels = vec![0u8; wusize * h as usize];
    for y in 0..h as usize {
        let f = raw[y * (wusize + 1)];
        let row = &raw[y * (wusize + 1) + 1..(y + 1) * (wusize + 1)];
        match f {
            0 => pixels[y * wusize..(y + 1) * wusize].copy_from_slice(row),
            2 => {
                if y == 0 {
                    return Err(PngDecodeErr);
                }
                for x in 0..wusize {
                    pixels[y * wusize + x] =
                        row[x].wrapping_add(pixels[(y - 1) * wusize + x]);
                }
            }
            _ => return Err(PngDecodeErr),
        }
    }
    Ok(PngImage { w, h, palette, pixels, text })
}

// ── Downscale: census + grout-hairline transfer (live-law replay) ────

/// Minimum fill coverage (as a fraction of the destination box's source-
/// pixel area) for a destination cell to render as a fill class rather
/// than GAP. The live rasterizer fills a cell when any of its 16 sub-
/// samples hits a tile; the canonical raster is `box_px` source pixels
/// per destination cell, so a fill census of `frac·box_px` source pixels
/// corresponds to a live sub-sample hit with high probability. Tuned on
/// the L2-vs-live battery; a pub const so phase 2 can re-tune.
pub const DOWNSCALE_FILL_MIN_FRAC: f64 = 1.0 / 16.0;

/// Downscale (crop-and-replay) a canonical raster from its world window
/// to the destination world window at `w × h` pixels.
///
/// Returns `None` when `dst_window` is not contained in `src_window`
/// (consumer aspect outside the covered range, or a shrunken canonical
/// window) — the caller must then fall back to live generation. Both
/// windows are origin-centered consumer/canonical law windows, so
/// containment is a componentwise half-extent test.
///
/// # The law (why not plain area averaging)
///
/// The rasterizer's grout is TOPOLOGICAL, not geometric: the boundary
/// pass paints a cell [`BORDER`] when its left or upper (screen)
/// neighbor has a different tile owner — a one-cell line at ANY
/// resolution — and the straddle rule adds grout where a cell genuinely
/// straddles two pieces. A naive area average of a high-resolution
/// canonical raster therefore ERASES grout (a 1–2 px hairline is far
/// below any area threshold) and diverges from a live re-render on
/// most boundary cells (measured 62% cell difference before this law).
///
/// The downscale is a **grout-network transfer**: the canonical raster's
/// own grout lines ARE the complete tile-boundary network (the live
/// boundary pass at destination scale paints exactly the same network —
/// every live grout cell abuts a tile boundary, and every tile boundary
/// carries canonical grout pixels). All buffers here are in
/// [`Raster`] buffer orientation (row 0 = bottom = `min.y`); world cell
/// (i, r) spans `[min.x + i·sx, …) × [min.y + r·sy, …)`.
///
/// 1. **Census** (per destination cell): integer counts of fill-class
///    source pixels (0..=8), grout source pixels, and GAP source pixels
///    in the cell's source box.
/// 2. **Grout transfer**: every canonical [`BORDER`] pixel marks its own
///    destination cell (the cell containing the pixel center). Which
///    adjacent cell the live law paints for a boundary depends on where
///    the seam sits inside the destination cell (its subsample phase):
///    the first majority-new cell for p < 0.375, the straddle cell
///    itself for the K=4 tie zone, the cell beyond for p > 0.625, plus
///    a tie-break-dependent second cell in the tie zone. The seam lies
///    within half a source pixel of the canonical grout pixel, so the
///    pixel's own cell is the live painter cell for most phases and
///    within Chebyshev distance 1 for all of them. No directional
///    correction can beat this: the phase — and the generator's
///    tile-order tie-break, which decides the second cell — is not
///    recoverable from a class raster. At 1:1 every transfer is the
///    identity, so an identity downscale is byte-exact.
/// 3. **Compose** (per destination cell): a transferred mark renders
///    [`BORDER`] when the cell has an owner proxy (any fill or grout
///    source pixel — ownerless GAP cells are never marked by the live
///    pass either); else the majority fill class when the census
///    reaches [`DOWNSCALE_FILL_MIN_FRAC`] of the box (the live sliver
///    rule: any real tile presence fills the cell); else [`GAP`].
///
/// Documented residuals vs a live re-render (quantified by the
/// thumbnail battery in `tess-tui`, which is why that battery asserts a
/// *structural* bound — grout-network agreement within Chebyshev
/// distance 1, exact fill classes — not byte equality): thin
/// foreground-claimed features can wash out (the live fg rule needs
/// thinness information the class raster does not carry); grout marks
/// land ±1 cell when a boundary's phase picks a different adjacent
/// cell than the transfer; live can paint a second, tie-break-dependent
/// grout cell next to a straddle seam that the class raster cannot
/// predict; and near-threshold coverage can flip fill↔GAP (16-point
/// subsample presence vs true area).
pub fn downscale(
    src: &Raster,
    src_window: &BBox,
    dst_window: &BBox,
    w: u32,
    h: u32,
) -> Option<Raster> {
    let eps = 1e-9;
    let (sw, sh) = (src_window.size().x, src_window.size().y);
    let (dw, dh) = (dst_window.size().x, dst_window.size().y);
    if dw <= 0.0 || dh <= 0.0 || sw <= 0.0 || sh <= 0.0 {
        return None;
    }
    if dst_window.min.x < src_window.min.x - eps
        || dst_window.min.y < src_window.min.y - eps
        || dst_window.max.x > src_window.max.x + eps
        || dst_window.max.y > src_window.max.y + eps
    {
        return None;
    }
    let sx = sw / src.w as f64; // canonical source-pixel size (world)
    let sy = sh / src.h as f64;
    let dx = dw / w as f64; // destination cell size (world)
    let dy = dh / h as f64;
    let n = (w * h) as usize;
    // Edge-nudge: window math lands exactly on cell edges at identity
    // and integer-divisible scales; a half-ulp nudge keeps floor/ceil
    // from grabbing a neighbor row/column. (The previous area-weighted
    // law was insensitive to this; integer census is not.)
    let ex = 1e-9 * sw.max(1.0);
    let ey = 1e-9 * sh.max(1.0);

    // Pass 1 — per-destination-cell census over its source box
    // (integer counts; all source pixels carry equal area).
    let mut fill = vec![0u32; n * 9];
    let mut grout_px = vec![0u32; n];
    let mut gap_px = vec![0u32; n];
    for rb in 0..h {
        let wy0 = dst_window.min.y + rb as f64 * dy;
        let wy1 = wy0 + dy;
        let fy0 = (wy0 - src_window.min.y + ey) / sy;
        let fy1 = (wy1 - src_window.min.y - ey) / sy;
        let iy0 = (fy0.floor().max(0.0)) as u32;
        let iy1 = (fy1.ceil().min(src.h as f64)) as u32;
        for cx in 0..w {
            let wx0 = dst_window.min.x + cx as f64 * dx;
            let wx1 = wx0 + dx;
            let fx0 = (wx0 - src_window.min.x + ex) / sx;
            let fx1 = (wx1 - src_window.min.x - ex) / sx;
            let ix0 = (fx0.floor().max(0.0)) as u32;
            let ix1 = (fx1.ceil().min(src.w as f64)) as u32;
            let cell = (rb * w + cx) as usize;
            for r in iy0..iy1.min(src.h) {
                for i in ix0..ix1.min(src.w) {
                    let v = src.pixels[(r * src.w + i) as usize];
                    match v {
                        BORDER => grout_px[cell] += 1,
                        GAP => gap_px[cell] += 1,
                        OUTLINE => {} // never occurs in canonical rasters
                        v if (v as usize) < 9 => fill[cell * 9 + v as usize] += 1,
                        _ => {}
                    }
                }
            }
        }
    }

    // Pass 2 — grout-network transfer (see the law docs): every canonical
    // BORDER pixel is a fragment of the tile-boundary network and marks
    // its own destination cell. The live painter cell for a boundary is
    // the mark cell for most seam phases and adjacent for the rest — no
    // directional correction is recoverable from a class raster.
    let cell_of = |wx: f64, wy: f64| -> Option<usize> {
        if wx < dst_window.min.x - eps
            || wx > dst_window.max.x + eps
            || wy < dst_window.min.y - eps
            || wy > dst_window.max.y + eps
        {
            return None;
        }
        let cx = ((wx - dst_window.min.x) / dx).floor().clamp(0.0, w as f64 - 1.0) as u32;
        let rb = ((wy - dst_window.min.y) / dy).floor().clamp(0.0, h as f64 - 1.0) as u32;
        Some((rb * w + cx) as usize)
    };
    let mut mark = vec![false; n];
    for r in 0..src.h {
        for i in 0..src.w {
            if src.pixels[(r * src.w + i) as usize] != BORDER {
                continue;
            }
            let gx = src_window.min.x + (i as f64 + 0.5) * sx;
            let gy = src_window.min.y + (r as f64 + 0.5) * sy;
            if let Some(cell) = cell_of(gx, gy) {
                mark[cell] = true;
            }
        }
    }

    // Pass 3 — compose, mirroring the live rules.
    let box_px = dx * dy / (sx * sy);
    let fill_min = (box_px * DOWNSCALE_FILL_MIN_FRAC).ceil().max(1.0) as u32;
    let mut out = Raster {
        w,
        h,
        pixels: vec![GAP; n],
    };
    for cell in 0..n {
        let f = &fill[cell * 9..cell * 9 + 9];
        let has_owner = grout_px[cell] > 0 || f.iter().any(|&c| c > 0);
        let v = if mark[cell] && has_owner {
            BORDER
        } else {
            let mut best = 0usize;
            let mut bestc = 0u32;
            for (k, &c) in f.iter().enumerate() {
                if c > bestc {
                    bestc = c;
                    best = k;
                }
            }
            if bestc >= fill_min {
                best as u8
            } else {
                GAP
            }
        };
        out.pixels[cell] = v;
    }
    Some(out)
}

// ── Canonical render engine ─────────────────────────────────────────

/// A canonical preview render: the index raster over the canonical
/// window, the window actually used (possibly shrunk), the *unshrunk*
/// law half (so consumers can derive their own law windows without a
/// probe), and the symmetry facts captured from the generation.
pub struct CanonicalRender {
    pub raster: Raster,
    pub window: BBox,
    pub half0: f64,
    pub tiles: usize,
    pub symmetry: SymmetryMeta,
}

/// Render the canonical preview for `tiling` at `effective_params`
/// (the caller's preview-effective params — the front ends own the
/// glb depth pin) in `mode`, over the canonical square window
/// covering consumer aspects `[ASPECT_MIN, ASPECT_MAX]`.
///
/// Window derivation mirrors the shared preview pipeline ([`crate::app::preview_render`]):
/// the ±10-unit probe (on the ORIGINAL params, as the front ends do) →
/// aspect 1.0 law window → double the half to get the canonical square →
/// generate with shrink-and-retry on refusal (origin-centered, so the
/// shared window-centered shrink keeps the square centered).
/// The raster uses the 9-entry identity palette (raw class-index
/// space, sentinels intact).
pub fn render_canonical(
    tiling: &dyn Tiling,
    effective_params: &crate::params::ParamSet,
    original_params: &crate::params::ParamSet,
    mode: ColorMode,
) -> CanonicalRender {
    let law = preview_probe_window(tiling, original_params, 1.0);
    let half0 = law.size().y / 2.0;
    // Canonical square: minimal square containing every consumer law
    // window in [ASPECT_MIN, ASPECT_MAX].
    let ch = half0 * (1.0 / ASPECT_MIN).max(ASPECT_MAX); // = 2*half0
    let square = BBox::new(Vec2::new(-ch, -ch), Vec2::new(ch, ch));
    let (result, window) = generate_preview_window(tiling, effective_params, square);

    let identity9: Vec<u8> = (0..9).collect();
    let raster = if result.tiles.is_empty() {
        Raster { w: CANON_SIZE, h: CANON_SIZE, pixels: vec![GAP; (CANON_SIZE * CANON_SIZE) as usize] }
    } else {
        raster::raster(&result.tiles, &window, CANON_SIZE, CANON_SIZE, mode, &identity9)
    };
    CanonicalRender {
        raster,
        window,
        half0,
        tiles: result.tiles.len(),
        symmetry: result.symmetry,
    }
}

// ── The store ───────────────────────────────────────────────────────

/// Metadata keys embedded as PNG tEXt chunks.
mod meta {
    pub const VERSION: &str = "tess-preview-version";
    pub const ID: &str = "tess-tiling-id";
    pub const PARAMS: &str = "tess-params-key";
    pub const MODE: &str = "tess-mode";
    pub const WINDOW: &str = "tess-window";
    pub const HALF0: &str = "tess-half0";
    pub const TILES: &str = "tess-tiles";
    pub const GROUP: &str = "tess-group";
    pub const LATTICE: &str = "tess-lattice";
}

/// A decoded canonical preview from the store.
pub struct CanonicalPreview {
    pub raster: Raster,
    pub window: BBox,
    pub half0: f64,
    pub tiles: usize,
    pub symmetry: SymmetryMeta,
}

/// Parse a [`WallpaperGroup`] from its Display form.
pub fn parse_group(s: &str) -> Option<WallpaperGroup> {
    WallpaperGroup::ALL.iter().copied().find(|g| g.to_string() == s)
}

/// Parse a [`LatticeKind`] from its Display form.
pub fn parse_lattice(s: &str) -> Option<LatticeKind> {
    [
        LatticeKind::Oblique,
        LatticeKind::Rectangular,
        LatticeKind::CenteredRectangular,
        LatticeKind::Square,
        LatticeKind::Hexagonal,
        LatticeKind::None,
    ]
    .into_iter()
    .find(|l| l.to_string() == s)
}

/// The disk store: a directory of canonical preview PNGs.
#[derive(Clone, Debug)]
pub struct PreviewStore {
    dir: PathBuf,
}

/// The file-name segment for a params key: `p` + first 8 hex digits of
/// the key's render-law-folded FNV-1a-64 (see [`RENDER_LAW_VERSION`]).
///
/// The render law is folded in as part of the hashed input, so a file
/// written under an older render law lands at a stale file name and
/// [`PreviewStore::load`] misses it — `tess-tui warm` re-renders. Any
/// edit to the producing sources (`paint.rs`, `raster.rs`,
/// `previews.rs`) changes this segment, including whitespace.
///
/// Public so `tess-tui warm` can report the stored key segment in its
/// per-card table without re-parsing file names.
pub fn params_segment(params_key: &str) -> String {
    let mut bytes = Vec::with_capacity(params_key.len() + 8);
    bytes.extend_from_slice(params_key.as_bytes());
    bytes.extend_from_slice(&RENDER_LAW_VERSION.to_le_bytes());
    format!("p{:08x}", (fnv1a64(&bytes) >> 32) as u32)
}

/// The preview file name for `(id, params_key, mode)`.
pub fn preview_file_name(id: &str, params_key: &str, mode: ColorMode) -> String {
    format!("{}_{}_{}.png", id, params_segment(params_key), mode.label())
}

impl PreviewStore {
    /// Wrap an explicit directory (tests, phase-2 GUI wiring).
    pub fn at_dir(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Resolve the store location (see the module docs): the
    /// `TESS_PREVIEWS_DIR` override, a `previews/` directory at or
    /// above the current directory, else the XDG cache fallback.
    /// Returns `None` when no location resolves — callers degrade to
    /// live generation. Never panics.
    pub fn resolve() -> Option<Self> {
        if let Ok(dir) = std::env::var("TESS_PREVIEWS_DIR") {
            if !dir.is_empty() {
                return Some(Self { dir: PathBuf::from(dir) });
            }
        }
        let cwd = std::env::current_dir().ok()?;
        let mut dir: Option<&Path> = Some(cwd.as_path());
        while let Some(d) = dir {
            let candidate = d.join("previews");
            if candidate.is_dir() {
                return Some(Self { dir: candidate });
            }
            dir = d.parent();
        }
        let base = std::env::var("XDG_CACHE_HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".cache")))?;
        Some(Self { dir: base.join("tessellix").join("previews") })
    }

    /// The store directory.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The path a preview for `(id, params_key, mode)` is stored at.
    pub fn path_for(&self, id: &str, params_key: &str, mode: ColorMode) -> PathBuf {
        self.dir.join(preview_file_name(id, params_key, mode))
    }

    /// Load and validate the canonical preview for `(id, params_key,
    /// mode)`. Returns `None` on absent file, decode failure, or any
    /// metadata mismatch (version, id, params key, mode label, size).
    /// Never panics.
    pub fn load(
        &self,
        id: &str,
        params_key: &str,
        mode: ColorMode,
    ) -> Option<CanonicalPreview> {
        let bytes = std::fs::read(self.path_for(id, params_key, mode)).ok()?;
        let img = png_decode(&bytes).ok()?;
        let text: HashMap<&str, &str> = img
            .text
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let version: u32 = text.get(meta::VERSION)?.parse().ok()?;
        if version != PREVIEW_VERSION
            || text.get(meta::ID)? != &id
            || text.get(meta::PARAMS)? != &params_key
            || text.get(meta::MODE)? != &mode.label()
            || img.w != CANON_SIZE
            || img.h != CANON_SIZE
        {
            return None;
        }
        let mut parts = text.get(meta::WINDOW)?.split(',');
        let hx: f64 = parts.next()?.parse().ok()?;
        let hy: f64 = parts.next()?.parse().ok()?;
        if !(hx.is_finite() && hy.is_finite() && hx > 0.0 && hy > 0.0) {
            return None;
        }
        let half0: f64 = text.get(meta::HALF0)?.parse().ok()?;
        if !(half0.is_finite() && half0 > 0.0) {
            return None;
        }
        let tiles: usize = text.get(meta::TILES)?.parse().ok()?;
        let group = parse_group(text.get(meta::GROUP)?)?;
        let lattice = parse_lattice(text.get(meta::LATTICE)?)?;
        // PNG rows are top-down; `Raster.pixels` is bottom-up
        // (`Raster::at` flips) — convert back so consumers see the
        // same buffer orientation `render_canonical` produced.
        let w = img.w as usize;
        let mut pixels = vec![0u8; img.pixels.len()];
        for y in 0..img.h as usize {
            let dst_row = img.h as usize - 1 - y;
            pixels[dst_row * w..(dst_row + 1) * w]
                .copy_from_slice(&img.pixels[y * w..(y + 1) * w]);
        }
        Some(CanonicalPreview {
            raster: Raster { w: img.w, h: img.h, pixels },
            window: BBox::new(Vec2::new(-hx, -hy), Vec2::new(hx, hy)),
            half0,
            tiles,
            symmetry: SymmetryMeta::new(group, lattice),
        })
    }

    /// Delete every `*.png` that belongs to no current key in the store
    /// (e.g. files left behind by a render-law change — see
    /// [`params_segment`]). An orphan is a file for which NO expected
    /// path matches; everything else is preserved. Returns the number
    /// deleted.  Never touches anything else in the store directory.
    ///
    /// `expected` is the full set of [`PreviewStore::path_for`] paths
    /// for the registry's cards under the *current* key formula — the
    /// caller (`tess-tui warm`) computes it from the registry, so a
    /// failed render cannot delete valid files.
    pub fn prune_orphans(&self, expected: &[PathBuf]) -> std::io::Result<usize> {
        let expected: std::collections::HashSet<PathBuf> = expected.iter().cloned().collect();
        let mut deleted = 0usize;
        for entry in std::fs::read_dir(&self.dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"))
                && !expected.contains(&path)
            {
                std::fs::remove_file(&path)?;
                deleted += 1;
            }
        }
        Ok(deleted)
    }

    /// Store a canonical render. Writes atomically (temp file + rename)
    /// so a concurrent reader never sees a torn file.
    pub fn store_render(
        &self,
        id: &str,
        params_key: &str,
        mode: ColorMode,
        render: &CanonicalRender,
    ) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.dir)?;
        let (hx, hy) = (
            (render.window.max.x - render.window.min.x) / 2.0,
            (render.window.max.y - render.window.min.y) / 2.0,
        );
        let img = PngImage {
            w: render.raster.w,
            h: render.raster.h,
            // PLTE: the mode's ramp at the class slots (viewable in
            // true colors), background at GAP, grout at BORDER; the
            // palette must cover the highest used index (255).
            palette: {
                let ramp = ramp_for_mode(mode);
                let mut p = vec![(0u8, 0u8, 0u8); 256];
                for (i, &c) in ramp.iter().enumerate() {
                    p[i] = paint::rgb(c);
                }
                p[GAP as usize] = paint::rgb(paint::BACKGROUND);
                p[BORDER as usize] = paint::rgb(paint::BORDER);
                p
            },
            pixels: {
                // Buffer-orientation conversion: `Raster.pixels` is
                // bottom-up; PNG rows are top-down (`Raster::at` order).
                let w = render.raster.w as usize;
                let mut px = vec![0u8; render.raster.pixels.len()];
                for y in 0..render.raster.h as usize {
                    let src_row = render.raster.h as usize - 1 - y;
                    px[y * w..(y + 1) * w]
                        .copy_from_slice(&render.raster.pixels[src_row * w..(src_row + 1) * w]);
                }
                px
            },
            text: vec![
                (meta::VERSION.to_string(), PREVIEW_VERSION.to_string()),
                (meta::ID.to_string(), id.to_string()),
                (meta::PARAMS.to_string(), params_key.to_string()),
                (meta::MODE.to_string(), mode.label().to_string()),
                (
                    meta::WINDOW.to_string(),
                    format!("{hx},{hy}"),
                ),
                (meta::HALF0.to_string(), format!("{}", render.half0)),
                (meta::TILES.to_string(), render.tiles.to_string()),
                (meta::GROUP.to_string(), render.symmetry.group.to_string()),
                (meta::LATTICE.to_string(), render.symmetry.lattice.to_string()),
            ],
        };
        let bytes = png_encode(&img);
        let path = self.path_for(id, params_key, mode);
        let tmp = self.dir.join(format!(
            ".{}.tmp",
            preview_file_name(id, params_key, mode)
        ));
        {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(&bytes)?;
            f.sync_all().ok();
        }
        std::fs::rename(&tmp, &path)?;
        Ok(path)
    }
}

// ── tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::OUTLINE;

    const PAL: [u8; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

    /// A synthetic two-class view: a class-0 square on the left half, a
/// class-1 square on the right half, GAP margins above/below. The
/// shared seam renders as grout — so the view carries all three
/// regimes (two fills, a grout seam, surrounding gap) that the
/// downscale law has to preserve.
    fn synthetic_raster(w: u32, h: u32) -> (Raster, BBox) {
        let window = BBox::new(Vec2::new(-2.0, -2.0), Vec2::new(2.0, 2.0));
        let mk = |seed: u8, x0: f64, x1: f64| crate::tiling::Tile {
            family: crate::tiling::FamilyTag::None,
            reflected: false,
            proto: seed,
            seed: seed as u32,
            level: 0,
            poly: crate::geometry::Polygon::from_slice(&[
                Vec2::new(x0, -1.0),
                Vec2::new(x1, -1.0),
                Vec2::new(x1, 1.0),
                Vec2::new(x0, 1.0),
            ]),
        };
        let left = mk(8, -2.0, 0.0); // class 8 % 8 = 0
        let right = mk(1, 0.0, 2.0); // class 1
        let r = raster::raster(&[left, right], &window, w, h, ColorMode::Pattern, &PAL);
        (r, window)
    }

    #[test]
    fn adler_crc_known_vectors() {
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E60398);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn zlib_round_trip_stored_and_textual() {
        // A highly compressible raster-like buffer: long runs.
        let mut raw = Vec::new();
        for y in 0..480u32 {
            for x in 0..480u32 {
                raw.push(if (x / 40 + y / 40) % 2 == 0 { 3 } else { 254 });
            }
        }
        let z = zlib_compress(&raw);
        assert!(z.len() < raw.len() / 4, "flat runs must compress: {} vs {}", z.len(), raw.len());
        let back = zlib_decompress(&z).expect("round trip");
        assert_eq!(back, raw);
    }

    #[test]
    fn zlib_round_trip_random_and_empty() {
        // Deterministic pseudo-random data (worst case for LZ77).
        let mut raw = Vec::new();
        let mut x: u64 = 0x243F6A8885A308D3;
        for _ in 0..100_000 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            raw.push((x >> 33) as u8);
        }
        let z = zlib_compress(&raw);
        let back = zlib_decompress(&z).expect("round trip");
        assert_eq!(back, raw);
        let empty = zlib_compress(b"");
        assert_eq!(zlib_decompress(&empty).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn zlib_rejects_corrupt() {
        let z = zlib_compress(b"hello world, hello world");
        let mut bad = z.clone();
        let mid = bad.len() / 2;
        bad[mid] ^= 0xFF;
        // Bit-flipping mid-stream must either fail or (rarely) still
        // decode — but a broken ADLER must always fail.
        if let Ok(back) = zlib_decompress(&bad) {
            assert_eq!(back, b"hello world, hello world".to_vec());
        }
        let mut bad_sum = z;
        let n = bad_sum.len();
        bad_sum[n - 1] ^= 0x01;
        assert!(zlib_decompress(&bad_sum).is_err(), "checksum must gate");
    }

    #[test]
    fn png_round_trip_with_metadata() {
        let (r, _) = synthetic_raster(64, 48);
        let img = PngImage {
            w: 64,
            h: 48,
            palette: {
                let mut p = vec![(0u8, 0u8, 0u8); 256];
                for (i, &c) in paint::PALETTE.iter().enumerate() {
                    p[i] = paint::rgb(c);
                }
                p[GAP as usize] = paint::rgb(paint::BACKGROUND);
                p[BORDER as usize] = paint::rgb(paint::BORDER);
                p
            },
            pixels: {
                let mut px = vec![0u8; r.pixels.len()];
                for y in 0..48usize {
                    let src_row = 48 - 1 - y;
                    px[y * 64..(y + 1) * 64]
                        .copy_from_slice(&r.pixels[src_row * 64..(src_row + 1) * 64]);
                }
                px
            },
            text: vec![
                (meta::VERSION.to_string(), "1".to_string()),
                (meta::ID.to_string(), "square".to_string()),
            ],
        };
        let bytes = png_encode(&img);
        let back = png_decode(&bytes).expect("decode own PNG");
        assert_eq!(back.w, 64);
        assert_eq!(back.h, 48);
        assert_eq!(back.pixels, img.pixels);
        assert_eq!(back.text[0].0, meta::VERSION);
        assert_eq!(back.text[0].1, "1");
        assert_eq!(back.text[1].1, "square");
        // Palette round-trips: GAP/BORDER colors visible.
        assert_eq!(back.palette[254], paint::rgb(paint::BACKGROUND));
        assert_eq!(back.palette[255], paint::rgb(paint::BORDER));
    }

    #[test]
    fn png_rejects_foreign_and_corrupt() {
        assert!(png_decode(b"not a png").is_err());
        let (r, _) = synthetic_raster(16, 16);
        let img = PngImage {
            w: 16,
            h: 16,
            palette: vec![(0, 0, 0); 256],
            pixels: r.pixels.clone(),
            text: vec![],
        };
        let mut bytes = png_encode(&img);
        // Corrupt a body byte (IDAT region — flip something late).
        let mid = bytes.len() * 3 / 4;
        bytes[mid] ^= 0x55;
        // CRC must catch it.
        assert!(png_decode(&bytes).is_err(), "CRC must gate corrupt files");
    }

    #[test]
    fn downscale_identity_when_same_window_and_size() {
        let (r, window) = synthetic_raster(80, 80);
        let out = downscale(&r, &window, &window, 80, 80).expect("contained");
        assert_eq!(out.pixels, r.pixels, "identity mapping must be exact");
    }

    #[test]
    fn downscale_rejects_uncontained_window() {
        let (r, window) = synthetic_raster(40, 40);
        // Wider than the source: not contained.
        let wide = BBox::new(Vec2::new(-3.0, -1.0), Vec2::new(3.0, 1.0));
        assert!(downscale(&r, &window, &wide, 30, 10).is_none());
        // Taller than the source: not contained.
        let tall = BBox::new(Vec2::new(-1.0, -3.0), Vec2::new(1.0, 3.0));
        assert!(downscale(&r, &window, &tall, 10, 30).is_none());
    }

    #[test]
    fn downscale_preserves_two_class_structure() {
        // 2× downscale of the synthetic pattern: both fill classes and
        // the seam grout must survive (programmatic structure checks,
        // not looks).
        let (r, window) = synthetic_raster(160, 160);
        let out = downscale(&r, &window, &window, 80, 80).expect("same window fits");
        let class_at = |out: &Raster, x: u32, y: u32| {
            let c = out.at(x, y);
            assert!(c != OUTLINE);
            c
        };
        // Left half carries class 0, right half class 1; the tiles span
        // world y ∈ [-1, 1] = output rows 20..60 (window is 4×4 world).
        let band = 20..60;
        let left0 = band.clone().filter(|&y| (0..40).any(|x| class_at(&out, x, y) == 0)).count();
        let right1 = band.clone().filter(|&y| (40..80).any(|x| class_at(&out, x, y) == 1)).count();
        assert!(left0 >= 30, "class 0 must fill the left half band, rows {left0}");
        assert!(right1 >= 30, "class 1 must fill the right half band, rows {right1}");
        // The seam (screen column ≈ 40) survives as grout within the band.
        let seam = band.clone().filter(|&y| class_at(&out, 39, y) == BORDER || class_at(&out, 40, y) == BORDER).count();
        assert!(seam >= 30, "the seam grout line must survive, rows {seam}");
        // The GAP margins above/below the tile band survive.
        let gap = (0..80).filter(|&x| class_at(&out, x, 5) == GAP).count();
        assert!(gap >= 75, "outer gap above the band must survive, cols {gap}");
        // Determinism.
        let out2 = downscale(&r, &window, &window, 80, 80).unwrap();
        assert_eq!(out.pixels, out2.pixels);
    }

    #[test]
    fn downscale_crops_horizontally_for_wide_aspect() {
        // A 2:1 crop of the synthetic window keeps both fill classes.
        let (r, window) = synthetic_raster(160, 160);
        let dst = BBox::new(Vec2::new(-1.5, -1.0), Vec2::new(1.5, 1.0));
        let out = downscale(&r, &window, &dst, 60, 20).expect("contained");
        let left0 = (0..20).filter(|&y| (0..30).any(|x| out.at(x, y) == 0)).count();
        let right1 = (0..20).filter(|&y| (30..60).any(|x| out.at(x, y) == 1)).count();
        assert!(left0 >= 8, "class 0 must survive the 2:1 crop, rows {left0}");
        assert!(right1 >= 8, "class 1 must survive the 2:1 crop, rows {right1}");
    }

    #[test]
    fn parse_group_lattice_round_trip() {
        for g in WallpaperGroup::ALL {
            assert_eq!(parse_group(&g.to_string()), Some(g));
        }
        for l in [
            LatticeKind::Oblique,
            LatticeKind::Rectangular,
            LatticeKind::CenteredRectangular,
            LatticeKind::Square,
            LatticeKind::Hexagonal,
            LatticeKind::None,
        ] {
            assert_eq!(parse_lattice(&l.to_string()), Some(l));
        }
        assert_eq!(parse_group("nope"), None);
        assert_eq!(parse_lattice("nope"), None);
    }

    /// Review R4: `ramp_for_mode` is the single delegation to
    /// `paint::palette_for` — every mode's ramp is exactly the palette
    /// table (no second 11-arm match to drift), and the eight distinct
    /// ramps are pairwise-distinct tables with distinct entries inside
    /// each (slot 0 is the shared light-gray "single" tone by design —
    /// distinctness is per-table, not per-entry across tables).
    #[test]
    fn ramp_for_mode_is_the_single_palette_source_and_ramps_are_distinct() {
        // Delegation: every mode's ramp IS paint::palette_for's.
        for m in ColorMode::ALL {
            assert_eq!(
                ramp_for_mode(m).as_ptr(),
                paint::palette_for(m).as_ptr(),
                "{m:?}: ramp_for_mode must delegate to palette_for (single source)"
            );
            assert_eq!(ramp_for_mode(m), paint::palette_for(m), "{m:?}: ramp contents");
        }

        // The mode → table grouping: modes sharing a table are exactly
        // the rainbow family (Single/Pattern/Proto/Shape); the other
        // seven modes each own their table.
        let tables: Vec<(&str, &[u32])> = ColorMode::ALL
            .iter()
            .map(|&m| (m.label(), ramp_for_mode(m)))
            .collect();

        // Distinct tables: collect the unique ramp tables (by identity
        // of first entry + length is not enough — compare contents) and
        // assert pairwise inequality across the eight distinct ramps.
        let mut unique: Vec<&[u32]> = Vec::new();
        for &(_, ramp) in &tables {
            if !unique.iter().any(|u| u.as_ptr() == ramp.as_ptr()) {
                unique.push(ramp);
            }
        }
        assert_eq!(
            unique.len(),
            8,
            "the eleven modes must fold onto exactly eight distinct ramp tables, got {}",
            unique.len()
        );
        for i in 0..unique.len() {
            for j in (i + 1)..unique.len() {
                assert_ne!(
                    unique[i], unique[j],
                    "ramp tables {i} and {j} must differ (distinct ramps)"
                );
            }
        }

        // Entries distinct within every ramp (the per-table pins in
        // paint.rs stay the byte-level authority; this is the census).
        for &(_, ramp) in &tables {
            for a in 0..ramp.len() {
                for b in (a + 1)..ramp.len() {
                    assert_ne!(ramp[a], ramp[b], "ramp entries {a}/{b} collide: {ramp:x?}");
                }
            }
        }
    }

    #[test]
    fn file_name_covers_params_dimension() {
        // Every key — including the empty defaults key — lands at a
        // render-law-folded segment: a file written under an older law
        // is never found again (the whole point of the fold).
        let mut empty_bytes = Vec::new();
        empty_bytes.extend_from_slice(&RENDER_LAW_VERSION.to_le_bytes());
        assert_eq!(
            preview_file_name("square", "", ColorMode::Proto),
            format!("square_p{:08x}_proto.png", (fnv1a64(&empty_bytes) >> 32) as u32)
        );
        let k = "scale=1,rotation=0";
        let mut bytes = k.as_bytes().to_vec();
        bytes.extend_from_slice(&RENDER_LAW_VERSION.to_le_bytes());
        let name = preview_file_name("star-cross", k, ColorMode::Pattern);
        assert_eq!(
            name,
            format!("star-cross_p{:08x}_pattern.png", (fnv1a64(&bytes) >> 32) as u32)
        );
    }

    /// A local fixture tiling (tess-core cannot depend on
    /// tess-tilings' registry): a parameterless square grid on a
    /// unit lattice, defaulting to Pattern.
    struct SquareGrid;
    impl crate::tiling::Tiling for SquareGrid {
        fn id(&self) -> &'static str {
            "square"
        }
        fn name(&self) -> &'static str {
            "Square grid"
        }
        fn description(&self) -> &'static str {
            "test fixture"
        }
        fn category(&self) -> crate::TilingCategory {
            crate::TilingCategory::Uniform
        }
        fn params(&self) -> &'static [crate::params::ParamSpec] {
            &[]
        }
        fn generate(
            &self,
            _params: &crate::params::ParamSet,
            q: &crate::tiling::Query,
        ) -> crate::tiling::TilingResult {
            use crate::tiling::Tile;
            let mut tiles = Vec::new();
            let x0 = q.region.min.x.floor() as i64 - 1;
            let x1 = q.region.max.x.ceil() as i64 + 1;
            let y0 = q.region.min.y.floor() as i64 - 1;
            let y1 = q.region.max.y.ceil() as i64 + 1;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    tiles.push(Tile {
                        family: crate::tiling::FamilyTag::None,
                        reflected: false,
                        proto: 0,
                        seed: ((x + y).rem_euclid(8)) as u32,
                        level: 0,
                        poly: crate::geometry::Polygon::from_slice(&[
                            Vec2::new(x as f64, y as f64),
                            Vec2::new(x as f64 + 1.0, y as f64),
                            Vec2::new(x as f64 + 1.0, y as f64 + 1.0),
                            Vec2::new(x as f64, y as f64 + 1.0),
                        ]),
                    });
                }
            }
            crate::tiling::TilingResult {
                tiles,
                symmetry: SymmetryMeta::new(WallpaperGroup::P4m, LatticeKind::Square),
                periodic: Some([
                    Vec2::new(1.0, 0.0),
                    Vec2::new(0.0, 1.0),
                ]),
                message: None,
            }
        }
    }

    #[test]
    fn store_round_trip_and_validation() {
        let dir = std::env::temp_dir().join(format!(
            "tess-previews-test-{}-{}",
            std::process::id(),
            fnv1a64(b"store_round_trip")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let store = PreviewStore::at_dir(&dir);
        let t = SquareGrid;
        let params = crate::params::ParamSet::default_for(t.params());
        let render = render_canonical(&t, &params, &params, ColorMode::Pattern);
        let key = "scale=1.0,rotation=0"; // arbitrary non-default key
        let path = store.store_render("square", key, ColorMode::Pattern, &render).unwrap();
        assert!(path.exists());
        let loaded = store.load("square", key, ColorMode::Pattern).expect("valid load");
        assert_eq!(loaded.raster.w, CANON_SIZE);
        assert_eq!(loaded.raster.h, CANON_SIZE);
        assert_eq!(loaded.raster.pixels, render.raster.pixels, "pixel round trip");
        assert!((loaded.window.size().x - render.window.size().x).abs() < 1e-9);
        assert!((loaded.half0 - render.half0).abs() < 1e-9);
        assert_eq!(loaded.tiles, render.tiles);
        assert_eq!(loaded.symmetry.lattice, render.symmetry.lattice);
        assert_eq!(loaded.symmetry.group, render.symmetry.group);

        // Wrong params key → miss.
        assert!(store.load("square", "scale=2.0,rotation=0", ColorMode::Pattern).is_none());
        // Wrong mode → miss.
        assert!(store.load("square", key, ColorMode::Proto).is_none());
        // Wrong id → miss.
        assert!(store.load("hexagon", key, ColorMode::Pattern).is_none());
        // Corrupt file → miss (never panic).
        let mut bytes = std::fs::read(&path).unwrap();
        let mid = bytes.len() * 2 / 3;
        bytes[mid] ^= 0xA5;
        std::fs::write(&path, &bytes).unwrap();
        assert!(store.load("square", key, ColorMode::Pattern).is_none(), "corrupt must miss");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn staleness_version_key_rewarming() {
        // Touch the recorded version → load misses (warm would
        // re-render); restore → load hits again.
        let dir = std::env::temp_dir().join(format!(
            "tess-previews-test-{}-{}",
            std::process::id(),
            fnv1a64(b"staleness")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let store = PreviewStore::at_dir(&dir);
        let t = SquareGrid;
        let params = crate::params::ParamSet::default_for(t.params());
        let render = render_canonical(&t, &params, &params, ColorMode::Pattern);
        store.store_render(t.id(), "", t.default_color_mode(), &render).unwrap();
        assert!(store.load(t.id(), "", t.default_color_mode()).is_some());
        let path = store.path_for(t.id(), "", t.default_color_mode());
        let bytes = std::fs::read(&path).unwrap();
        // Bump the version text: find the tEXt chunk and rewrite "1"→"9".
        let needle = b"tess-preview-version\0".len();
        let pos = bytes
            .windows(needle)
            .position(|w| w == b"tess-preview-version\0")
            .expect("version tEXt present");
        let mut bumped = bytes.clone();
        bumped[pos + needle] = b'9'; // version "9" ≠ PREVIEW_VERSION
        std::fs::write(&path, &bumped).unwrap();
        assert!(
            store.load(t.id(), "", t.default_color_mode()).is_none(),
            "a foreign/stale version must miss → warm re-renders"
        );
        std::fs::write(&path, &bytes).unwrap();
        assert!(store.load(t.id(), "", t.default_color_mode()).is_some(), "restore → hit");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn render_law_is_folded_into_the_store_key() {
        // The staleness law, re-pinned: the file-name segment must
        // differ from the stale (pre-render-law-fold) formula — otherwise
        // a file written under an older render law would keep validating
        // under the current one and `warm` would report a false hit.
        let key = "scale=1,rotation=0\u{00b0}";
        let stale = format!("p{:08x}", (fnv1a64(key.as_bytes()) >> 32) as u32);
        assert_ne!(
            params_segment(key),
            stale,
            "a stale key must never validate under the current render law"
        );
        // The law must be derived from exactly the three producing
        // files: any edit to paint.rs, raster.rs or previews.rs changes
        // the hash (and via RENDER_LAW_VERSION, the segment).
        assert_eq!(
            RENDER_LAW_VERSION,
            fnv1a64(
                concat!(
                    include_str!("paint.rs"),
                    include_str!("raster.rs"),
                    include_str!("previews.rs"),
                )
                .as_bytes()
            ),
            "the render law must be the FNV-1a of the three producing files"
        );
    }

    #[test]
    fn prune_orphans_deletes_only_unmatched_pngs() {
        // A prune must delete stale-key files (orphans) but never touch
        // expected or non-png files.
        let dir = std::env::temp_dir().join(format!(
            "tess-previews-prune-{}-{}",
            std::process::id(),
            fnv1a64(b"prune-orphans")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = PreviewStore::at_dir(&dir);
        let live = dir.join("a_pdeadbeef_pattern.png");
        let orphan = dir.join("b_p00d00d00_pattern.png");
        let sidecar = dir.join("NOTES.txt");
        std::fs::write(&live, b"x").unwrap();
        std::fs::write(&orphan, b"y").unwrap();
        std::fs::write(&sidecar, b"keep me").unwrap();
        let deleted = store.prune_orphans(&[live.clone()]).unwrap();
        assert_eq!(deleted, 1, "one orphan must be deleted");
        assert!(live.exists(), "expected file must survive");
        assert!(!orphan.exists(), "orphan must be deleted");
        assert!(sidecar.exists(), "non-png files must survive");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fnv1a64_known_vector() {
        assert_eq!(fnv1a64(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a64(b"a"), 0xaf63dc4c8601ec8c);
    }

    #[test]
    fn canonical_render_keeps_aspect_one_square() {
        // SquareGrid's unit basis → law half = 1.3 at aspect 1.0; the
        // canonical window doubles it to the origin-centered ±2.6 square
        // and half0 stores the unshrunk law half.
        let t = SquareGrid;
        let params = crate::params::ParamSet::default_for(t.params());
        let render = render_canonical(&t, &params, &params, ColorMode::Pattern);
        assert!((render.half0 - 1.3).abs() < 1e-12, "half0 = {}", render.half0);
        assert!((render.window.min.x + 2.6).abs() < 1e-12 && (render.window.max.x - 2.6).abs() < 1e-12);
        assert!((render.window.min.y + 2.6).abs() < 1e-12 && (render.window.max.y - 2.6).abs() < 1e-12);
        assert!(render.tiles > 0, "square grid renders tiles");
    }

    #[test]
    fn canonical_render_refusal_shrinks_square_and_keeps_half0() {
        struct RefusingGrid;
        impl crate::tiling::Tiling for RefusingGrid {
            fn id(&self) -> &'static str { "refusing-canon" }
            fn name(&self) -> &'static str { "Refusing fixture" }
            fn description(&self) -> &'static str { "test fixture" }
            fn category(&self) -> crate::TilingCategory { crate::TilingCategory::Uniform }
            fn params(&self) -> &'static [crate::params::ParamSpec] { &[] }
            fn generate(
                &self,
                _params: &crate::params::ParamSet,
                _q: &crate::tiling::Query,
            ) -> crate::tiling::TilingResult {
                crate::tiling::TilingResult {
                    tiles: vec![],
                    symmetry: SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None),
                    periodic: None,
                    message: Some("refused"),
                }
            }
        }
        // No periodic basis, no tiles → fallback law half 8; canonical
        // square ±16 shrinks three times to ±16·0.4·0.16·0.064.
        let t = RefusingGrid;
        let params = crate::params::ParamSet::default_for(t.params());
        let render = render_canonical(&t, &params, &params, ColorMode::Pattern);
        let half = 8.0 * 2.0 * 0.4 * 0.16 * 0.064;
        assert!((render.half0 - 8.0).abs() < 1e-12, "half0 = {}", render.half0);
        assert!((render.window.max.x - half).abs() < 1e-12, "window half = {}", render.window.max.x);
        assert!((render.window.min.x + half).abs() < 1e-12);
        assert_eq!(render.tiles, 0);
        assert!(render.raster.pixels.iter().all(|&v| v == GAP), "refusal yields a gap raster");
    }

    #[test]
    fn canonical_square_window_contains_law_windows() {
        // For every covered aspect, the consumer law window derived
        // from the canonical `half0` must fit inside the canonical
        // window — the containment the thumb/GUI consumers rely on.
        let t = SquareGrid;
        let params = crate::params::ParamSet::default_for(t.params());
        let render = render_canonical(&t, &params, &params, ColorMode::Pattern);
        for &a in &[0.5f64, 0.75, 1.0, 1.25, 1.3333, 1.5556, 2.0] {
            let (hx, hy) = if a >= 1.0 {
                (render.half0 * a, render.half0)
            } else {
                (render.half0, render.half0 / a)
            };
            assert!(
                hx <= render.window.size().x / 2.0 + 1e-9 && hy <= render.window.size().y / 2.0 + 1e-9,
                "aspect {a}: law window ({hx},{hy}) must fit the canonical window {:?}",
                render.window.size()
            );
        }
    }
}