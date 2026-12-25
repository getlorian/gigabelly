//! Stores the last scan locally so the app can show it at startup. A file that
//! fails validation is ignored.

use crate::balance::Balance;
use crate::kind::Kind;
use crate::tree::{Node, Tree, F_DIR, ROOT};
use std::io::{self, BufRead, BufReader, Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"BELLY\0\0\x01";
/// Magic and checksum.
const HEAD: usize = 40;
/// Raw bytes collected before they are compressed.
const CHUNK: usize = 1 << 16;

fn put(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}
fn byte(b: &mut impl BufRead) -> Option<u8> {
    let x = *b.fill_buf().ok()?.first()?;
    b.consume(1);
    Some(x)
}
fn take(b: &mut impl BufRead) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let x = byte(b)?;
        v |= u64::from(x & 0x7f) << shift;
        if x & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}
fn text(b: &mut impl BufRead) -> Option<String> {
    let n = take(b)?;
    let mut s = Vec::new();
    b.take(n).read_to_end(&mut s).ok()?;
    String::from_utf8(s).ok().filter(|s| s.len() as u64 == n)
}
fn put_text(out: &mut Vec<u8>, s: &str) {
    put(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

pub fn encode(t: &Tree) -> io::Result<Vec<u8>> {
    let root = t.root_path.to_str().ok_or(io::ErrorKind::InvalidData)?;
    // Compressed piece by piece, because a raw copy of a large scan takes over 100 MB.
    let mut z = lz4_flex::frame::FrameEncoder::new([&MAGIC[..], &[0; HEAD - MAGIC.len()]].concat());
    let mut raw = Vec::with_capacity(CHUNK + 256);
    put_text(&mut raw, root);
    put(&mut raw, t.scanned_at);
    put(&mut raw, t.skipped.len() as u64);
    t.skipped.iter().for_each(|s| put_text(&mut raw, s));
    put(&mut raw, t.nodes.len() as u64);
    for (i, n) in t.nodes.iter().enumerate() {
        raw.push(n.flags);
        put(&mut raw, n.size);
        put(&mut raw, i as u64 - u64::from(n.parent));
        put(&mut raw, n.mtime.into());
        put(&mut raw, n.name_len.into());
        if n.flags & F_DIR != 0 {
            put(&mut raw, n.files.into());
            put(&mut raw, n.child_count.into());
            put(&mut raw, n.child_start.into());
        }
        if raw.len() >= CHUNK {
            z.write_all(&raw)?;
            raw.clear();
        }
    }
    // Names are stored in node order, so name offsets are not saved.
    z.write_all(&raw)?;
    z.write_all(t.names.as_bytes())?;
    // Added later. A file that ends here is from an older version.
    if let Some(b) = &t.balance {
        raw.clear();
        [b.found, b.shared, b.unseen, b.spare, b.used].into_iter().for_each(|v| put(&mut raw, v));
        z.write_all(&raw)?;
    }
    let mut out = z.finish().map_err(io::Error::other)?;
    let sum = blake3::hash(&out[HEAD..]);
    out[MAGIC.len()..HEAD].copy_from_slice(sum.as_bytes());
    Ok(out)
}

pub fn decode(file: &[u8]) -> Option<Tree> {
    read(Cursor::new(file))
}

/// Reads the file twice, first for the checksum, so that it is never held in memory.
fn read(mut file: impl Read + Seek) -> Option<Tree> {
    let mut head = [0; HEAD];
    file.read_exact(&mut head).ok()?;
    let sum = head.strip_prefix(MAGIC)?;
    let mut hash = blake3::Hasher::new();
    let size = io::copy(&mut file, &mut hash).ok()?;
    if hash.finalize().as_bytes() != sum {
        return None;
    }
    file.seek(SeekFrom::Start(HEAD as u64)).ok()?;
    // LZ4 cannot expand data more than 255 times, which limits what a damaged count can reserve.
    let most = usize::try_from(size).ok()?.saturating_mul(255);
    let b = &mut BufReader::with_capacity(CHUNK, lz4_flex::frame::FrameDecoder::new(BufReader::with_capacity(CHUNK, file)));
    let root_path = PathBuf::from(text(b)?);
    let scanned_at = take(b)?;
    let skipped = (0..take(b)?).map(|_| text(b)).collect::<Option<Vec<_>>>()?;
    let count = u32::try_from(take(b)?).ok()?;
    if count == 0 {
        return None;
    }
    let mut nodes = Vec::with_capacity((count as usize).min(most));
    let mut name_off = 0u32;
    for i in 0..count {
        let flags = byte(b)?;
        let size = take(b)?;
        let parent = i.checked_sub(u32::try_from(take(b)?).ok()?)?;
        let mtime = u32::try_from(take(b)?).ok()?;
        let name_len = u16::try_from(take(b)?).ok()?;
        let (mut files, mut child_count, mut child_start) = (1, 0, 0);
        if flags & F_DIR != 0 {
            files = u32::try_from(take(b)?).ok()?;
            child_count = u32::try_from(take(b)?).ok()?;
            child_start = u32::try_from(take(b)?).ok()?;
            if child_count > 0 && (child_start <= i || child_start.checked_add(child_count)? > count) {
                return None;
            }
        }
        // All tree traversals rely on parents preceding children.
        if (parent >= i) != (i == ROOT) {
            return None;
        }
        nodes.push(Node { size, name_off, parent, child_start, child_count, files, mtime, name_len, kind: Kind::Folder, flags });
        name_off = name_off.checked_add(name_len.into())?;
    }
    let mut names = Vec::with_capacity((name_off as usize).min(most));
    b.by_ref().take(u64::from(name_off)).read_to_end(&mut names).ok()?;
    let mut names = String::from_utf8(names).ok()?;
    names.shrink_to_fit();
    if names.len() != name_off as usize {
        return None;
    }
    for n in &mut nodes {
        let name = names.get(n.name_off as usize..n.name_off as usize + n.name_len as usize)?;
        if n.flags & F_DIR == 0 {
            n.kind = Kind::of_file(name);
        }
    }
    let mut next = || take(b);
    let balance = next().and_then(|found| Some(Balance { found, shared: next()?, unseen: next()?, spare: next()?, used: next()? }));
    Some(Tree { root_path, scanned_at, skipped, shared: balance.map_or(0, |b| b.shared), balance, nodes, names })
}

pub fn load(file: &Path) -> Option<Tree> {
    read(std::fs::File::open(file).ok()?)
}
