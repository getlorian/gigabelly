//! Keeps the last scan on this computer, so the app opens with something to
//! show. Anything odd about the file means "no scan", never a wrong one.

use crate::kind::Kind;
use crate::tree::{Node, Tree, F_DIR, ROOT};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"BELLY\0\0\x01";

fn put(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}
fn take(b: &mut &[u8]) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let (&x, rest) = b.split_first()?;
        *b = rest;
        v |= u64::from(x & 0x7f) << shift;
        if x & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}
fn text(b: &mut &[u8]) -> Option<String> {
    let n = usize::try_from(take(b)?).ok()?;
    let (s, rest) = b.split_at_checked(n)?;
    *b = rest;
    String::from_utf8(s.to_vec()).ok()
}
fn put_text(out: &mut Vec<u8>, s: &str) {
    put(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

pub fn encode(t: &Tree) -> io::Result<Vec<u8>> {
    let root = t.root_path.to_str().ok_or(io::ErrorKind::InvalidData)?;
    let mut raw = Vec::with_capacity(t.nodes.len() * 14 + t.names.len() + 256);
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
    }
    // Names were added in the same order as the nodes, so offsets need no space.
    raw.extend_from_slice(t.names.as_bytes());

    let mut z = lz4_flex::frame::FrameEncoder::new(Vec::with_capacity(raw.len() / 3));
    z.write_all(&raw)?;
    let body = z.finish().map_err(io::Error::other)?;
    let mut out = Vec::with_capacity(body.len() + 40);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(blake3::hash(&body).as_bytes());
    out.extend_from_slice(&body);
    Ok(out)
}

pub fn decode(file: &[u8]) -> Option<Tree> {
    let body = file.strip_prefix(MAGIC)?;
    let (sum, body) = body.split_at_checked(32)?;
    if blake3::hash(body).as_bytes() != sum {
        return None;
    }
    let mut raw = Vec::new();
    lz4_flex::frame::FrameDecoder::new(body).read_to_end(&mut raw).ok()?;
    let b = &mut raw.as_slice();
    let root_path = PathBuf::from(text(b)?);
    let scanned_at = take(b)?;
    let skipped = (0..take(b)?).map(|_| text(b)).collect::<Option<Vec<_>>>()?;
    let count = u32::try_from(take(b)?).ok()?;
    if count == 0 {
        return None;
    }
    let mut nodes = Vec::with_capacity((count as usize).min(raw.len()));
    let mut name_off = 0u32;
    for i in 0..count {
        let (&flags, rest) = b.split_first()?;
        *b = rest;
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
        // Every loop over the tree relies on parents coming first.
        if (parent >= i) != (i == ROOT) {
            return None;
        }
        nodes.push(Node { size, name_off, parent, child_start, child_count, files, mtime, name_len, kind: Kind::Folder, flags });
        name_off = name_off.checked_add(name_len.into())?;
    }
    let names = std::str::from_utf8(b).ok()?.to_string();
    if names.len() != name_off as usize {
        return None;
    }
    for n in &mut nodes {
        let name = names.get(n.name_off as usize..n.name_off as usize + n.name_len as usize)?;
        if n.flags & F_DIR == 0 {
            n.kind = Kind::of_file(name);
        }
    }
    Some(Tree { root_path, scanned_at, skipped, nodes, names })
}

pub fn load(file: &Path) -> Option<Tree> {
    decode(&std::fs::read(file).ok()?)
}
