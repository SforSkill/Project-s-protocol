//! Replay container (`PSRP`). Payload encoding belongs to the caller: the game
//! records its simulation inputs (`ps_sim_net::record` in Project-s-simulation).
//!
//! Version 2 (written since 0.2.0):
//!
//! ```text
//! "PSRP" | u32 version=2 | u32 header_len | header
//! block*   : u8 kind=1 | u32 first_tick | u32 last_tick | u32 frames
//!            | u32 raw_len | u32 stored_len | u8 codec | u32 fnv1a(stored) | stored
//!            stored = codec(raw), raw = { u32 tick | u32 len | payload }*
//! index    : u8 kind=2 | u32 n | { u32 first_tick | u32 last_tick | u32 frames | u64 offset }*
//! trailer  : u8 kind=3 | [u8;32] sha256(bytes before the trailer) | u16 sig_len | sig
//!            | u16 sig_len | u64 index_offset | "PSRE"
//! ```
//!
//! - **Compression**: each block is DEFLATE-compressed (`codec` 1) unless that
//!   does not save space (`codec` 0, stored).
//! - **Time index**: the index maps tick ranges to byte offsets, so a reader
//!   seeks without decoding earlier blocks ([`ReplayFile::frames_in`]).
//! - **Integrity**: every block carries a checksum; the trailer holds the
//!   SHA-256 of the whole file before it and an optional signature of that
//!   digest (made and checked by the caller, e.g. the server's Ed25519 key).
//! - **Crash tolerance**: a file cut by a crash has no index and no trailer.
//!   It is read up to its last complete block ([`Status::Unfinished`]); the
//!   writer closes a block at least every [`BLOCK_TICKS`] ticks, so a crash
//!   loses at most one second at 128 Hz.
//! - **History**: version 1 files (`{ u32 len | u32 fnv1a | payload }*`, no
//!   ticks, no compression) are still read, by [`ReplayReader`] and
//!   [`ReplayFile`] alike.

use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};

pub const MAGIC: [u8; 4] = *b"PSRP";
pub const END_MAGIC: [u8; 4] = *b"PSRE";
/// Version written by [`ReplayWriter`].
pub const FORMAT_VERSION: u32 = 2;
/// Oldest version still read.
pub const MIN_FORMAT_VERSION: u32 = 1;
pub const MAX_FRAME: usize = 1 << 20;
/// Largest uncompressed block accepted on read (and produced on write).
pub const MAX_BLOCK: usize = 8 << 20;
/// A block is closed once it spans this many ticks (1 s at 128 Hz).
pub const BLOCK_TICKS: u32 = 128;
/// ... or holds this many raw bytes.
pub const BLOCK_BYTES: usize = 256 << 10;
/// Longest signature kept in the trailer.
pub const MAX_SIGNATURE: usize = 1024;

const KIND_BLOCK: u8 = 1;
const KIND_INDEX: u8 = 2;
const KIND_TRAILER: u8 = 3;
const CODEC_STORED: u8 = 0;
const CODEC_DEFLATE: u8 = 1;
const BLOCK_HEAD: usize = 1 + 4 * 5 + 1 + 4;
const INDEX_ENTRY: usize = 4 * 3 + 8;
const TRAILER_FIXED: usize = 1 + 32 + 2 + 2 + 8 + 4;

#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("not a Projet S replay")]
    BadMagic,
    #[error("unsupported replay format version {0}")]
    Version(u32),
    #[error("frame too large")]
    TooLarge,
    #[error("frames must be written in tick order")]
    TickOrder,
    #[error("replay already finished")]
    Finished,
}

pub fn fnv1a(data: &[u8]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for b in data {
        h ^= *b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

/// One entry of the time index: a block, its tick range and where it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockInfo {
    pub first_tick: u32,
    pub last_tick: u32,
    pub frames: u32,
    /// Byte offset of the block from the start of the file.
    pub offset: u64,
}

/// Writes a version 2 replay. Frames are buffered into blocks; call
/// [`ReplayWriter::finish`] to write the index and the trailer.
pub struct ReplayWriter<W: Write> {
    out: W,
    hasher: Sha256,
    pub frames: u64,
    /// Bytes written so far (compressed).
    pub bytes: u64,
    /// Raw payload bytes received (before compression).
    pub raw_bytes: u64,
    raw: Vec<u8>,
    block_first: u32,
    block_last: u32,
    block_frames: u32,
    last_tick: Option<u32>,
    index: Vec<BlockInfo>,
    finished: bool,
    index_offset: Option<u64>,
}

impl<W: Write> ReplayWriter<W> {
    pub fn new(out: W, header: &[u8]) -> Result<Self, ReplayError> {
        if header.len() > MAX_FRAME {
            return Err(ReplayError::TooLarge);
        }
        let mut w = Self {
            out,
            hasher: Sha256::new(),
            frames: 0,
            bytes: 0,
            raw_bytes: 0,
            raw: Vec::new(),
            block_first: 0,
            block_last: 0,
            block_frames: 0,
            last_tick: None,
            index: Vec::new(),
            finished: false,
            index_offset: None,
        };
        let mut head = Vec::with_capacity(12 + header.len());
        head.extend_from_slice(&MAGIC);
        head.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        head.extend_from_slice(&(header.len() as u32).to_le_bytes());
        head.extend_from_slice(header);
        w.emit(&head)?;
        Ok(w)
    }

    fn emit(&mut self, b: &[u8]) -> Result<(), ReplayError> {
        self.out.write_all(b)?;
        self.hasher.update(b);
        self.bytes += b.len() as u64;
        Ok(())
    }

    /// Appends the frame of `tick`. Ticks never go backwards.
    pub fn frame(&mut self, tick: u32, payload: &[u8]) -> Result<(), ReplayError> {
        if self.finished {
            return Err(ReplayError::Finished);
        }
        if payload.len() > MAX_FRAME {
            return Err(ReplayError::TooLarge);
        }
        if self.last_tick.is_some_and(|t| tick < t) {
            return Err(ReplayError::TickOrder);
        }
        if self.block_frames > 0
            && (tick.saturating_sub(self.block_first) >= BLOCK_TICKS
                || self.raw.len() + payload.len() + 8 > BLOCK_BYTES)
        {
            self.close_block()?;
        }
        if self.block_frames == 0 {
            self.block_first = tick;
        }
        self.block_last = tick;
        self.block_frames += 1;
        self.last_tick = Some(tick);
        self.raw.extend_from_slice(&tick.to_le_bytes());
        self.raw
            .extend_from_slice(&(payload.len() as u32).to_le_bytes());
        self.raw.extend_from_slice(payload);
        self.frames += 1;
        self.raw_bytes += payload.len() as u64;
        Ok(())
    }

    fn close_block(&mut self) -> Result<(), ReplayError> {
        if self.block_frames == 0 {
            return Ok(());
        }
        let raw_len = self.raw.len();
        let packed = miniz_oxide::deflate::compress_to_vec(&self.raw, 6);
        let (codec, stored) = if packed.len() < self.raw.len() {
            (CODEC_DEFLATE, packed)
        } else {
            (CODEC_STORED, std::mem::take(&mut self.raw))
        };
        let info = BlockInfo {
            first_tick: self.block_first,
            last_tick: self.block_last,
            frames: self.block_frames,
            offset: self.bytes,
        };
        let mut head = Vec::with_capacity(BLOCK_HEAD);
        head.push(KIND_BLOCK);
        head.extend_from_slice(&info.first_tick.to_le_bytes());
        head.extend_from_slice(&info.last_tick.to_le_bytes());
        head.extend_from_slice(&info.frames.to_le_bytes());
        head.extend_from_slice(&(raw_len as u32).to_le_bytes());
        head.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        head.push(codec);
        head.extend_from_slice(&fnv1a(&stored).to_le_bytes());
        self.emit(&head)?;
        self.emit(&stored)?;
        self.index.push(info);
        self.raw.clear();
        self.block_frames = 0;
        Ok(())
    }

    /// Closes the current block and flushes it: a crash after this point loses
    /// nothing written before it.
    pub fn flush(&mut self) -> Result<(), ReplayError> {
        if !self.finished {
            self.close_block()?;
        }
        self.out.flush()?;
        Ok(())
    }

    /// SHA-256 of everything written so far. After [`Self::close`] and before
    /// [`Self::finish`], this is the digest the trailer will hold, the one to
    /// sign.
    pub fn digest(&self) -> [u8; 32] {
        self.hasher.clone().finalize().into()
    }

    /// Closes the last block and writes the index; returns the digest to sign.
    pub fn close(&mut self) -> Result<[u8; 32], ReplayError> {
        if self.finished {
            return Err(ReplayError::Finished);
        }
        self.close_block()?;
        let index_offset = self.bytes;
        let mut idx = Vec::with_capacity(5 + self.index.len() * INDEX_ENTRY);
        idx.push(KIND_INDEX);
        idx.extend_from_slice(&(self.index.len() as u32).to_le_bytes());
        for b in &self.index {
            idx.extend_from_slice(&b.first_tick.to_le_bytes());
            idx.extend_from_slice(&b.last_tick.to_le_bytes());
            idx.extend_from_slice(&b.frames.to_le_bytes());
            idx.extend_from_slice(&b.offset.to_le_bytes());
        }
        self.emit(&idx)?;
        self.finished = true;
        self.index_offset = Some(index_offset);
        Ok(self.digest())
    }

    /// Writes the trailer (digest and optional `signature` of it) and flushes.
    /// Calls [`Self::close`] first when needed.
    pub fn finish(&mut self, signature: Option<&[u8]>) -> Result<(), ReplayError> {
        if !self.finished {
            self.close()?;
        }
        let Some(index_offset) = self.index_offset.take() else {
            return Err(ReplayError::Finished);
        };
        let sig = signature.unwrap_or(&[]);
        if sig.len() > MAX_SIGNATURE {
            return Err(ReplayError::TooLarge);
        }
        let digest = self.digest();
        let mut t = Vec::with_capacity(TRAILER_FIXED + sig.len());
        t.push(KIND_TRAILER);
        t.extend_from_slice(&digest);
        t.extend_from_slice(&(sig.len() as u16).to_le_bytes());
        t.extend_from_slice(sig);
        t.extend_from_slice(&(sig.len() as u16).to_le_bytes());
        t.extend_from_slice(&index_offset.to_le_bytes());
        t.extend_from_slice(&END_MAGIC);
        self.out.write_all(&t)?;
        self.bytes += t.len() as u64;
        self.out.flush()?;
        Ok(())
    }

    pub fn blocks(&self) -> &[BlockInfo] {
        &self.index
    }

    pub fn into_inner(self) -> W {
        self.out
    }
}

/// How a file ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Index and trailer present, digest verified.
    Complete,
    /// No trailer (recording interrupted): readable up to the last complete
    /// block.
    Unfinished,
    /// A damaged block or a digest mismatch: readable up to the damage.
    Corrupt,
    /// Version 1 file: no index, no digest; frames are checked one by one.
    Legacy,
}

/// A whole replay in memory, with random access by tick.
#[derive(Debug, Clone)]
pub struct ReplayFile<'a> {
    pub version: u32,
    pub header: &'a [u8],
    pub status: Status,
    pub blocks: Vec<BlockInfo>,
    /// SHA-256 recorded in the trailer (verified when `status` is `Complete`).
    pub digest: Option<[u8; 32]>,
    pub signature: Option<&'a [u8]>,
    /// Frames of a version 1 file (offset, length): they carry no tick.
    legacy: Vec<(usize, usize)>,
    bytes: &'a [u8],
}

/// A decoded frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// `None` in version 1 files: the tick is inside the payload.
    pub tick: Option<u32>,
    pub payload: Vec<u8>,
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

fn parse_head(b: &[u8]) -> Result<(u32, usize, usize), ReplayError> {
    if b.len() < 12 {
        return Err(ReplayError::Io(io::ErrorKind::UnexpectedEof.into()));
    }
    if b[..4] != MAGIC {
        return Err(ReplayError::BadMagic);
    }
    let v = u32_at(b, 4).unwrap_or(0);
    if !(MIN_FORMAT_VERSION..=FORMAT_VERSION).contains(&v) {
        return Err(ReplayError::Version(v));
    }
    let n = u32_at(b, 8).unwrap_or(0) as usize;
    if n > MAX_FRAME {
        return Err(ReplayError::TooLarge);
    }
    if b.len() < 12 + n {
        return Err(ReplayError::Io(io::ErrorKind::UnexpectedEof.into()));
    }
    Ok((v, 12, 12 + n))
}

/// Reads one block at `at`: (info, codec, stored range, end offset).
fn block_at(b: &[u8], at: usize) -> Option<(BlockInfo, u8, usize, std::ops::Range<usize>)> {
    if *b.get(at)? != KIND_BLOCK {
        return None;
    }
    let first_tick = u32_at(b, at + 1)?;
    let last_tick = u32_at(b, at + 5)?;
    let frames = u32_at(b, at + 9)?;
    let raw_len = u32_at(b, at + 13)? as usize;
    let stored_len = u32_at(b, at + 17)? as usize;
    let codec = *b.get(at + 21)?;
    let sum = u32_at(b, at + 22)?;
    if raw_len > MAX_BLOCK || stored_len > MAX_BLOCK || last_tick < first_tick {
        return None;
    }
    let start = at + BLOCK_HEAD;
    let stored = b.get(start..start + stored_len)?;
    if fnv1a(stored) != sum || (codec != CODEC_STORED && codec != CODEC_DEFLATE) {
        return None;
    }
    Some((
        BlockInfo {
            first_tick,
            last_tick,
            frames,
            offset: at as u64,
        },
        codec,
        raw_len,
        start..start + stored_len,
    ))
}

impl<'a> ReplayFile<'a> {
    /// Parses a replay held in memory. Never fails on a damaged tail: the
    /// readable part is kept and `status` says what happened.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ReplayError> {
        let (version, hs, he) = parse_head(bytes)?;
        let mut f = ReplayFile {
            version,
            header: &bytes[hs..he],
            status: Status::Legacy,
            blocks: Vec::new(),
            digest: None,
            signature: None,
            legacy: Vec::new(),
            bytes,
        };
        if version == 1 {
            let mut at = he;
            while let (Some(len), Some(sum)) = (u32_at(bytes, at), u32_at(bytes, at + 4)) {
                let len = len as usize;
                let Some(p) = (len <= MAX_FRAME)
                    .then(|| bytes.get(at + 8..at + 8 + len))
                    .flatten()
                else {
                    break;
                };
                if fnv1a(p) != sum {
                    break;
                }
                f.legacy.push((at + 8, len));
                at += 8 + len;
            }
            return Ok(f);
        }
        // Version 2: trust the trailer and the index only if the digest holds.
        if let Some(t) = Self::trailer(bytes) {
            let (digest, sig, index_offset, trailer_at) = t;
            let ok = <[u8; 32]>::from(Sha256::digest(&bytes[..trailer_at])) == digest;
            if ok && let Some(blocks) = Self::index(bytes, index_offset as usize, trailer_at) {
                f.blocks = blocks;
                f.digest = Some(digest);
                f.signature = (!sig.is_empty()).then_some(sig);
                f.status = Status::Complete;
                return Ok(f);
            }
            f.status = Status::Corrupt;
        }
        // Scan the blocks (unfinished or damaged file).
        let mut at = he;
        loop {
            match bytes.get(at) {
                Some(&KIND_BLOCK) => match block_at(bytes, at) {
                    Some((info, _, _, r)) => {
                        f.blocks.push(info);
                        at = r.end;
                    }
                    None => {
                        f.status = Status::Corrupt;
                        break;
                    }
                },
                Some(&KIND_INDEX) | Some(&KIND_TRAILER) => {
                    if f.status != Status::Corrupt {
                        f.status = Status::Unfinished;
                    }
                    break;
                }
                None => {
                    if f.status != Status::Corrupt {
                        f.status = Status::Unfinished;
                    }
                    break;
                }
                Some(_) => {
                    f.status = Status::Corrupt;
                    break;
                }
            }
        }
        Ok(f)
    }

    fn trailer(b: &'a [u8]) -> Option<([u8; 32], &'a [u8], u64, usize)> {
        let n = b.len();
        if n < TRAILER_FIXED || b[n - 4..] != END_MAGIC {
            return None;
        }
        let index_offset = u64_at(b, n - 12)?;
        let sig_len = u16::from_le_bytes([b[n - 14], b[n - 13]]) as usize;
        if sig_len > MAX_SIGNATURE || n < TRAILER_FIXED + sig_len {
            return None;
        }
        let at = n - TRAILER_FIXED - sig_len;
        if b[at] != KIND_TRAILER || u16::from_le_bytes([b[at + 33], b[at + 34]]) as usize != sig_len
        {
            return None;
        }
        let digest: [u8; 32] = b[at + 1..at + 33].try_into().ok()?;
        Some((digest, &b[at + 35..at + 35 + sig_len], index_offset, at))
    }

    fn index(b: &[u8], at: usize, end: usize) -> Option<Vec<BlockInfo>> {
        if *b.get(at)? != KIND_INDEX {
            return None;
        }
        let n = u32_at(b, at + 1)? as usize;
        if at + 5 + n.checked_mul(INDEX_ENTRY)? != end {
            return None;
        }
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let e = at + 5 + i * INDEX_ENTRY;
            v.push(BlockInfo {
                first_tick: u32_at(b, e)?,
                last_tick: u32_at(b, e + 4)?,
                frames: u32_at(b, e + 8)?,
                offset: u64_at(b, e + 12)?,
            });
        }
        Some(v)
    }

    /// Last tick covered (None for version 1 or an empty file).
    pub fn last_tick(&self) -> Option<u32> {
        self.blocks.last().map(|b| b.last_tick)
    }

    /// Frames of one block, decompressed and checked.
    pub fn block_frames(&self, block: &BlockInfo) -> Result<Vec<Frame>, ReplayError> {
        let corrupt = || ReplayError::Io(io::ErrorKind::InvalidData.into());
        let (_, codec, raw_len, r) =
            block_at(self.bytes, block.offset as usize).ok_or_else(corrupt)?;
        let stored = &self.bytes[r];
        let raw = if codec == CODEC_DEFLATE {
            miniz_oxide::inflate::decompress_to_vec_with_limit(stored, MAX_BLOCK)
                .map_err(|_| corrupt())?
        } else {
            stored.to_vec()
        };
        if raw.len() != raw_len {
            return Err(corrupt());
        }
        let mut out = Vec::with_capacity(block.frames as usize);
        let mut at = 0;
        while at < raw.len() {
            let tick = u32_at(&raw, at).ok_or_else(corrupt)?;
            let len = u32_at(&raw, at + 4).ok_or_else(corrupt)? as usize;
            let p = raw.get(at + 8..at + 8 + len).ok_or_else(corrupt)?;
            out.push(Frame {
                tick: Some(tick),
                payload: p.to_vec(),
            });
            at += 8 + len;
        }
        if out.len() != block.frames as usize {
            return Err(corrupt());
        }
        Ok(out)
    }

    /// Every readable frame, in order.
    pub fn frames(&self) -> Result<Vec<Frame>, ReplayError> {
        if self.version == 1 {
            return Ok(self
                .legacy
                .iter()
                .map(|&(at, len)| Frame {
                    tick: None,
                    payload: self.bytes[at..at + len].to_vec(),
                })
                .collect());
        }
        let mut v = Vec::new();
        for b in &self.blocks {
            v.extend(self.block_frames(b)?);
        }
        Ok(v)
    }

    /// Frames whose tick is in `from..=to`, decoding only the blocks that
    /// overlap the range (version 2). Version 1 files decode everything and
    /// return all frames, since their ticks are inside the payloads.
    pub fn frames_in(&self, from: u32, to: u32) -> Result<Vec<Frame>, ReplayError> {
        if self.version == 1 {
            return self.frames();
        }
        let mut v = Vec::new();
        for b in self
            .blocks
            .iter()
            .filter(|b| b.last_tick >= from && b.first_tick <= to)
        {
            v.extend(
                self.block_frames(b)?
                    .into_iter()
                    .filter(|f| f.tick.is_some_and(|t| t >= from && t <= to)),
            );
        }
        Ok(v)
    }

    /// Index of the block holding `tick`, or of the last block before it.
    pub fn block_for(&self, tick: u32) -> Option<usize> {
        let i = self.blocks.partition_point(|b| b.first_tick <= tick);
        i.checked_sub(1)
    }

    /// Bytes covered by the digest (for signature checks by the caller).
    pub fn signed_digest(&self) -> Option<[u8; 32]> {
        (self.status == Status::Complete)
            .then_some(self.digest)
            .flatten()
    }
}

/// Streaming reader: frames in order, from any `Read`, version 1 or 2.
pub struct ReplayReader<R: Read> {
    input: R,
    pub version: u32,
    pub header: Vec<u8>,
    /// Set when the file ended in the middle of a frame or a block, or a frame
    /// or block was corrupt. An unfinished version 2 file (no trailer) is not
    /// `truncated` if it ends on a block boundary: see `finished`.
    pub truncated: bool,
    /// Version 2: the index was reached (the recording was closed properly).
    pub finished: bool,
    pending: std::collections::VecDeque<Frame>,
}

fn read_full<R: Read>(r: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..])? {
            0 => break,
            k => n += k,
        }
    }
    Ok(n)
}

impl<R: Read> ReplayReader<R> {
    pub fn open(mut input: R) -> Result<Self, ReplayError> {
        let mut h = [0u8; 12];
        input.read_exact(&mut h)?;
        if h[..4] != MAGIC {
            return Err(ReplayError::BadMagic);
        }
        let v = u32::from_le_bytes([h[4], h[5], h[6], h[7]]);
        if !(MIN_FORMAT_VERSION..=FORMAT_VERSION).contains(&v) {
            return Err(ReplayError::Version(v));
        }
        let n = u32::from_le_bytes([h[8], h[9], h[10], h[11]]) as usize;
        if n > MAX_FRAME {
            return Err(ReplayError::TooLarge);
        }
        let mut header = vec![0u8; n];
        input.read_exact(&mut header)?;
        Ok(Self {
            input,
            version: v,
            header,
            truncated: false,
            finished: false,
            pending: Default::default(),
        })
    }

    /// Next complete, valid frame payload; `None` at the end (or at a damaged
    /// tail).
    pub fn next_frame(&mut self) -> Option<Vec<u8>> {
        self.read_frame().map(|f| f.payload)
    }

    /// Next frame with its tick (version 2).
    pub fn read_frame(&mut self) -> Option<Frame> {
        if self.version == 1 {
            return self.next_v1().map(|payload| Frame {
                tick: None,
                payload,
            });
        }
        if let Some(f) = self.pending.pop_front() {
            return Some(f);
        }
        if self.finished || self.truncated {
            return None;
        }
        let mut kind = [0u8; 1];
        match read_full(&mut self.input, &mut kind) {
            Ok(0) => return None,
            Ok(_) => {}
            Err(_) => {
                self.truncated = true;
                return None;
            }
        }
        if kind[0] != KIND_BLOCK {
            if kind[0] == KIND_INDEX {
                self.finished = true;
            } else {
                self.truncated = true;
            }
            return None;
        }
        let mut head = [0u8; BLOCK_HEAD];
        head[0] = KIND_BLOCK;
        if read_full(&mut self.input, &mut head[1..]).ok() != Some(BLOCK_HEAD - 1) {
            self.truncated = true;
            return None;
        }
        let stored_len = u32_at(&head, 17).unwrap_or(u32::MAX) as usize;
        if stored_len > MAX_BLOCK {
            self.truncated = true;
            return None;
        }
        let mut buf = head.to_vec();
        buf.resize(BLOCK_HEAD + stored_len, 0);
        if read_full(&mut self.input, &mut buf[BLOCK_HEAD..]).ok() != Some(stored_len) {
            self.truncated = true;
            return None;
        }
        let Some((info, ..)) = block_at(&buf, 0) else {
            self.truncated = true;
            return None;
        };
        let file = ReplayFile {
            version: 2,
            header: &[],
            status: Status::Unfinished,
            blocks: Vec::new(),
            digest: None,
            signature: None,
            legacy: Vec::new(),
            bytes: &buf,
        };
        match file.block_frames(&info) {
            Ok(v) => self.pending.extend(v),
            Err(_) => {
                self.truncated = true;
                return None;
            }
        }
        self.pending.pop_front()
    }

    fn next_v1(&mut self) -> Option<Vec<u8>> {
        let mut h = [0u8; 8];
        match read_full(&mut self.input, &mut h) {
            Ok(0) => return None,
            Ok(8) => {}
            _ => {
                self.truncated = true;
                return None;
            }
        }
        let len = u32::from_le_bytes([h[0], h[1], h[2], h[3]]) as usize;
        let sum = u32::from_le_bytes([h[4], h[5], h[6], h[7]]);
        if len > MAX_FRAME {
            self.truncated = true;
            return None;
        }
        let mut p = vec![0u8; len];
        if read_full(&mut self.input, &mut p).ok()? != len || fnv1a(&p) != sum {
            self.truncated = true;
            return None;
        }
        Some(p)
    }
}

/// Writes a version 1 file (tests of the backward-compatible reader only).
#[doc(hidden)]
pub fn write_v1(header: &[u8], frames: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(header);
    for p in frames {
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(&fnv1a(p).to_le_bytes());
        out.extend_from_slice(p);
    }
    out
}

#[cfg(test)]
mod tests;
