use super::*;

fn sample(n: u32) -> (Vec<u8>, Vec<(u32, Vec<u8>)>) {
    let mut frames = Vec::new();
    let mut w = ReplayWriter::new(Vec::new(), b"hdr").unwrap();
    for t in 0..n {
        // Repetitive payloads, like recorded commands: compressible.
        let p = format!("cmd tick={} buttons=0 yaw=1.25 pitch=-0.5", t % 7).into_bytes();
        w.frame(t, &p).unwrap();
        frames.push((t, p));
    }
    w.finish(None).unwrap();
    (w.into_inner(), frames)
}

#[test]
fn roundtrip_complete_file() {
    let (bytes, frames) = sample(1000);
    let f = ReplayFile::parse(&bytes).unwrap();
    assert_eq!(f.version, 2);
    assert_eq!(f.header, b"hdr");
    assert_eq!(f.status, Status::Complete);
    assert_eq!(f.blocks.len(), 1000usize.div_ceil(BLOCK_TICKS as usize));
    assert_eq!(f.last_tick(), Some(999));
    let all = f.frames().unwrap();
    assert_eq!(all.len(), 1000);
    for (got, (t, p)) in all.iter().zip(&frames) {
        assert_eq!(got.tick, Some(*t));
        assert_eq!(&got.payload, p);
    }
    // The streaming reader sees the same frames and the end of the file.
    let mut r = ReplayReader::open(&bytes[..]).unwrap();
    let mut n = 0;
    while let Some(fr) = r.read_frame() {
        assert_eq!(fr.tick, Some(n));
        n += 1;
    }
    assert_eq!(n, 1000);
    assert!(r.finished && !r.truncated);
}

#[test]
fn compression_saves_space() {
    let (bytes, frames) = sample(4096);
    let raw: usize = frames.iter().map(|(_, p)| p.len() + 8).sum();
    assert!(bytes.len() * 4 < raw, "{} vs {raw}", bytes.len());
}

#[test]
fn seek_by_tick_reads_only_overlapping_blocks() {
    let (bytes, _) = sample(1000);
    let f = ReplayFile::parse(&bytes).unwrap();
    let v = f.frames_in(300, 310).unwrap();
    assert_eq!(
        v.iter().map(|f| f.tick.unwrap()).collect::<Vec<_>>(),
        (300..=310).collect::<Vec<_>>()
    );
    assert_eq!(f.block_for(300), Some(2));
    assert_eq!(f.block_for(0), Some(0));
    assert_eq!(f.block_for(5000), Some(7));
}

#[test]
fn interrupted_recording_is_read_to_its_last_block() {
    let mut w = ReplayWriter::new(Vec::new(), b"h").unwrap();
    for t in 0..300 {
        w.frame(t, b"x").unwrap();
    }
    w.flush().unwrap(); // a crash right after a flush
    let bytes = w.into_inner();
    let f = ReplayFile::parse(&bytes).unwrap();
    assert_eq!(f.status, Status::Unfinished);
    assert_eq!(f.frames().unwrap().len(), 300);
    // Cut in the middle of the last block: the earlier blocks survive.
    let cut = &bytes[..bytes.len() - 3];
    let f = ReplayFile::parse(cut).unwrap();
    assert_eq!(f.status, Status::Corrupt);
    assert_eq!(f.frames().unwrap().len(), 256);
    let mut r = ReplayReader::open(cut).unwrap();
    let mut n = 0;
    while r.read_frame().is_some() {
        n += 1;
    }
    assert_eq!(n, 256);
    assert!(r.truncated && !r.finished);
}

#[test]
fn tampering_is_detected() {
    let (bytes, _) = sample(500);
    let mut bad = bytes.clone();
    bad[40] ^= 1; // inside the first block
    let f = ReplayFile::parse(&bad).unwrap();
    assert_eq!(f.status, Status::Corrupt);
    assert!(f.signed_digest().is_none());
    // A forged block with a recomputed checksum still breaks the digest.
    let f = ReplayFile::parse(&bytes).unwrap();
    let mut forged = bytes.clone();
    let b = f.blocks[1];
    let start = b.offset as usize + BLOCK_HEAD;
    let stored_len = u32_at(&forged, b.offset as usize + 17).unwrap() as usize;
    forged[start] ^= 0x10;
    let sum = fnv1a(&forged[start..start + stored_len]).to_le_bytes();
    forged[b.offset as usize + 22..b.offset as usize + 26].copy_from_slice(&sum);
    assert_ne!(ReplayFile::parse(&forged).unwrap().status, Status::Complete);
}

#[test]
fn signature_is_kept_and_digest_is_the_signed_one() {
    let mut w = ReplayWriter::new(Vec::new(), b"h").unwrap();
    for t in 0..10 {
        w.frame(t, b"abc").unwrap();
    }
    let d = w.close().unwrap();
    let sig = [7u8; 64];
    w.finish(Some(&sig)).unwrap();
    let bytes = w.into_inner();
    let f = ReplayFile::parse(&bytes).unwrap();
    assert_eq!(f.status, Status::Complete);
    assert_eq!(f.signed_digest(), Some(d));
    assert_eq!(f.signature, Some(&sig[..]));
}

#[test]
fn version_1_files_are_still_read() {
    let bytes = write_v1(b"old", &[b"one", b"two"]);
    let f = ReplayFile::parse(&bytes).unwrap();
    assert_eq!((f.version, f.status), (1, Status::Legacy));
    let v = f.frames().unwrap();
    assert_eq!(
        v.iter().map(|f| f.payload.as_slice()).collect::<Vec<_>>(),
        [b"one", b"two"]
    );
    let mut r = ReplayReader::open(&bytes[..]).unwrap();
    assert_eq!(r.next_frame().unwrap(), b"one");
    assert_eq!(r.next_frame().unwrap(), b"two");
    assert!(r.next_frame().is_none() && !r.truncated);
    let cut = &bytes[..bytes.len() - 2];
    let mut r = ReplayReader::open(cut).unwrap();
    assert_eq!(r.next_frame().unwrap(), b"one");
    assert!(r.next_frame().is_none() && r.truncated);
}

#[test]
fn rejects_bad_input() {
    assert!(matches!(
        ReplayReader::open(&b"XXXX00000000"[..]),
        Err(ReplayError::BadMagic)
    ));
    let mut v = MAGIC.to_vec();
    v.extend_from_slice(&9u32.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    assert!(matches!(
        ReplayFile::parse(&v),
        Err(ReplayError::Version(9))
    ));
    let mut w = ReplayWriter::new(Vec::new(), b"").unwrap();
    w.frame(5, b"a").unwrap();
    assert!(matches!(w.frame(4, b"a"), Err(ReplayError::TickOrder)));
    // A block header claiming a huge size is refused before allocating.
    let mut w = ReplayWriter::new(Vec::new(), b"").unwrap();
    w.frame(0, b"a").unwrap();
    w.flush().unwrap();
    let mut bytes = w.into_inner();
    bytes[12 + 13..12 + 17].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(ReplayFile::parse(&bytes).unwrap().status, Status::Corrupt);
}
